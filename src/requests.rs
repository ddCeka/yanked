use crate::parser::Directory;
use serde::Deserialize;
use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{self, Write},
    path::{Component, Path, PathBuf},
};
use ureq::{
    Agent, RequestBuilder,
    tls::{TlsConfig, TlsProvider},
    typestate::WithoutBody,
};
use yansi::Paint;

pub type ApiData = Vec<ApiObject>;

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum ApiResponse {
    Object(ApiObject),
    Array(ApiData),
    Message(ApiMessage),
}

#[derive(Deserialize, Debug)]
pub struct ApiMessage {
    message: String,
}

#[derive(Deserialize, Debug)]
pub struct ApiObject {
    name: String,
    url: String,
    download_url: Option<String>,
    #[serde(rename = "type")]
    object_type: String,
    target: Option<String>,
    submodule_git_url: Option<String>,
}

#[derive(Deserialize, Debug)]
struct BranchInfo {
    name: String,
}

impl ApiObject {
    fn unsupported_reason(&self) -> String {
        match self.object_type.as_str() {
            "symlink" => match &self.target {
                Some(target) => format!("'{}' is a symlink pointing to '{}'", self.name, target),
                None => format!("'{}' is a symlink", self.name),
            },
            "submodule" => match &self.submodule_git_url {
                Some(git_url) => {
                    format!("'{}' is a git submodule pointing to {}", self.name, git_url)
                }
                None => format!("'{}' is a git submodule", self.name),
            },
            other => format!("'{}' has unsupported type '{}'", self.name, other),
        }
    }
}

fn config_path() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("yanked").join("config.toml"));
    }

    #[cfg(not(windows))]
    if let Ok(home) = env::var("HOME")
        && !home.is_empty()
    {
        return Some(
            PathBuf::from(home)
                .join(".config")
                .join("yanked")
                .join("config.toml"),
        );
    }

    env::var("APPDATA")
        .or_else(|_| env::var("USERPROFILE").map(|p| format!("{p}\\.config")))
        .ok()
        .filter(|p| !p.is_empty())
        .map(|base| PathBuf::from(base).join("yanked").join("config.toml"))
}

pub fn save_token(token: &str) -> Result<PathBuf, Box<dyn Error>> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err("Token cannot be empty".into());
    }

    let path = config_path().ok_or("Could not determine config directory")?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut file = File::create(&path)?;
    writeln!(file, "github_token = \"{trimmed}\"")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }

    Ok(path)
}

fn resolve_token() -> Option<String> {
    if let Ok(token) = env::var("GITHUB_TOKEN")
        && !token.trim().is_empty()
    {
        return Some(token.trim().to_string());
    }

    let path = config_path()?;
    let content = fs::read_to_string(path).ok()?;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, val)) = line.split_once('=')
            && key.trim() == "github_token"
        {
            let token = val.trim().trim_matches(['"', '\'']).trim();
            if !token.is_empty() {
                return Some(token.to_string());
            }
        }
    }

    None
}

fn validate_entry_name(name: &str) -> Result<(), Box<dyn Error>> {
    let mut components = Path::new(name).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(()),
        _ => Err(format!("Unsafe entry name in API response: '{name}'").into()),
    }
}

fn get_with_auth(agent: &Agent, url: &str, token: Option<&str>) -> RequestBuilder<WithoutBody> {
    let mut req = agent.get(url).header("User-Agent", "yanked-cli");
    if let Some(t) = token {
        req = req.header("Authorization", format!("token {t}"));
    }
    req
}

fn resolve_branch_and_path(
    agent: &Agent,
    username: &str,
    repository: &str,
    ref_and_path: &str,
    token: Option<&str>,
) -> (String, String) {
    if ref_and_path.is_empty() {
        return (String::new(), String::new());
    }

    let branches_url =
        format!("https://api.github.com/repos/{username}/{repository}/branches?per_page=100");

    if let Ok(mut res) = get_with_auth(agent, &branches_url, token).call()
        && let Ok(body) = res.body_mut().read_to_string()
        && let Ok(branches) = serde_json::from_str::<Vec<BranchInfo>>(&body)
    {
        let mut best_match: Option<&str> = None;
        for b in &branches {
            let exact = ref_and_path == b.name;
            let prefix = ref_and_path
                .strip_prefix(&b.name)
                .is_some_and(|rest| rest.starts_with('/'));
            if (exact || prefix) && best_match.is_none_or(|prev| b.name.len() > prev.len()) {
                best_match = Some(&b.name);
            }
        }
        if let Some(branch) = best_match {
            let subpath = ref_and_path.strip_prefix(branch).unwrap_or("");
            return (branch.to_string(), subpath.to_string());
        }
    }

    match ref_and_path.split_once('/') {
        Some((branch, rest)) => (branch.to_string(), format!("/{rest}")),
        None => (ref_and_path.to_string(), String::new()),
    }
}

pub fn fetch_data(data: &Directory) -> Result<(), Box<dyn Error>> {
    let agent = create_agent();
    let token = resolve_token();
    let (branch, subpath) = resolve_branch_and_path(
        &agent,
        &data.username,
        &data.repository,
        &data.branch,
        token.as_deref(),
    );

    let url = if branch.is_empty() {
        format!(
            "https://api.github.com/repos/{}/{}/contents{}",
            data.username, data.repository, subpath
        )
    } else {
        format!(
            "https://api.github.com/repos/{}/{}/contents{}?ref={}",
            data.username, data.repository, subpath, branch
        )
    };

    download(&url, &agent, &data.root, &data.clone_path, token.as_deref())
}

fn create_agent() -> Agent {
    Agent::config_builder()
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .build(),
        )
        .http_status_as_error(false)
        .build()
        .new_agent()
}

fn build_request(
    url: &str,
    agent: &Agent,
    token: Option<&str>,
) -> Result<ApiResponse, Box<dyn Error>> {
    let res = get_with_auth(agent, url, token)
        .call()?
        .body_mut()
        .read_to_string()?;

    match serde_json::from_str(&res) {
        Ok(val) => {
            if let ApiResponse::Message(msg_object) = val {
                return Err(msg_object.message.into());
            }
            Ok(val)
        }
        Err(_) => Err("Error parsing api object, check the provided url".into()),
    }
}

fn download(
    url: &str,
    agent: &Agent,
    project_root: &str,
    clone_path: &Option<String>,
    token: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    let base_path = Path::new("./");

    let response = build_request(url, agent, token)?;

    match response {
        ApiResponse::Object(object) => {
            if object.object_type != "file" {
                return Err(object.unsupported_reason().into());
            }

            match clone_path {
                Some(p) => {
                    let target_dir = Path::new(p);
                    if !target_dir.exists() {
                        fs::create_dir_all(target_dir)?;
                    }
                    write_file(&object, target_dir, agent, token)?;
                }
                None => {
                    write_file(&object, base_path, agent, token)?;
                }
            }
        }

        ApiResponse::Array(entries) => {
            let target_dir = match clone_path.as_deref() {
                Some(".") => base_path.to_path_buf(),
                Some(p) => {
                    let dir = PathBuf::from(p);
                    if !dir.exists() {
                        fs::create_dir_all(&dir)?;
                    }
                    dir
                }
                None => {
                    let dir = base_path.join(project_root);
                    if !dir.exists() {
                        fs::create_dir_all(&dir)?;
                    }
                    dir
                }
            };

            process_entries(entries, agent, &target_dir, token)?;
        }

        ApiResponse::Message(_) => unreachable!("build_request converts Message into Err"),
    }

    Ok(())
}

fn process_entries(
    entries: ApiData,
    agent: &Agent,
    path: &Path,
    token: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    for obj in entries {
        validate_entry_name(&obj.name)?;
        match obj.object_type.as_str() {
            "dir" => {
                let next_path = path.join(&obj.name);
                if !next_path.exists() {
                    fs::create_dir_all(&next_path)?;
                }
                get_dir(&obj.url, agent, &next_path, token)?;
            }
            "file" => {
                write_file(&obj, path, agent, token)?;
            }
            _ => {
                log::warn!("Skipping {}", obj.unsupported_reason());
            }
        }
    }

    Ok(())
}

fn get_dir(
    url: &str,
    agent: &Agent,
    path: &Path,
    token: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    match build_request(url, agent, token)? {
        ApiResponse::Array(entries) => process_entries(entries, agent, path, token)?,
        ApiResponse::Object(obj) => {
            if obj.object_type == "file" {
                write_file(&obj, path, agent, token)?;
            } else {
                log::warn!("Skipping {}", obj.unsupported_reason());
            }
        }
        ApiResponse::Message(_) => unreachable!("build_request converts Message into Err"),
    }

    Ok(())
}

fn write_file(
    obj: &ApiObject,
    root_path: &Path,
    agent: &Agent,
    token: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    match &obj.download_url {
        Some(download_url) => {
            validate_entry_name(&obj.name)?;
            let new_path = root_path.join(&obj.name);

            let mut res = get_with_auth(agent, download_url, token).call()?;
            if !res.status().is_success() {
                return Err(
                    format!("Failed to download {}: HTTP {}", obj.name, res.status()).into(),
                );
            }

            let mut reader = res.body_mut().as_reader();
            let mut outfile = File::create(&new_path)
                .map_err(|e| format!("Failed to create '{}': {e}", new_path.display()))?;
            io::copy(&mut reader, &mut outfile)?;

            log::info!("{}", format!("+ {}", obj.name).green());

            Ok(())
        }
        None => Err("Could not get the download link!".into()),
    }
}
