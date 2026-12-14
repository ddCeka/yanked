use crate::parser::Directory;
use serde::Deserialize;
use std::{
    env,
    error::Error,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};
use ureq::{
    Agent,
    tls::{TlsConfig, TlsProvider},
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
}

fn config_path() -> Option<PathBuf> {
    if let Ok(xdg) = env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("yanked").join("config.toml"));
    }
    env::var("HOME").ok().filter(|h| !h.is_empty()).map(|home| {
        PathBuf::from(home)
            .join(".config")
            .join("yanked")
            .join("config.toml")
    })
}

pub fn save_token(token: &str) -> Result<PathBuf, Box<dyn Error>> {
    let trimmed = token.trim();
    if trimmed.is_empty() {
        return Err("Token cannot be empty".into());
    }

    let path = config_path().ok_or("Could not determine config directory ($HOME not set)")?;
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

pub fn fetch_data(data: &Directory) -> Result<(), Box<dyn Error>> {
    let url = if data.path.is_empty() {
        format!(
            "https://api.github.com/repos/{}/{}/contents/",
            data.username, data.repository
        )
    } else {
        format!(
            "https://api.github.com/repos/{}/{}/contents{}?ref={}",
            data.username, data.repository, data.path, data.branch
        )
    };

    let token = resolve_token();
    download(&url, &data.root, &data.clone_path, token.as_deref())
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
    let mut req = agent.get(url).header("User-Agent", "yanked-cli");

    if let Some(t) = token {
        req = req.header("Authorization", format!("token {t}"));
    }

    let res = req.call()?.body_mut().read_to_string()?;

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
    project_root: &str,
    clone_path: &Option<String>,
    token: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    let agent = create_agent();
    let path = Path::new("./");

    let response = build_request(url, &agent, token)?;

    match response {
        ApiResponse::Object(object) => match clone_path {
            Some(p) => {
                let path = Path::new(p);
                if !path.exists() {
                    fs::create_dir_all(path)?;
                }
                write_file(&object, path, &agent, token)?;
            }
            None => {
                write_file(&object, path, &agent, token)?;
            }
        },

        ApiResponse::Array(_) => match clone_path.as_deref() {
            Some(".") => {
                get_dir(url, &agent, path, token)?;
            }
            Some(p) => {
                let path = Path::new(p);
                if !path.exists() {
                    fs::create_dir_all(path)?;
                }
                get_dir(url, &agent, path, token)?;
            }
            None => {
                let next_path = path.join(project_root);
                if !next_path.exists() {
                    fs::create_dir_all(&next_path)?;
                }
                get_dir(url, &agent, &next_path, token)?;
            }
        },

        ApiResponse::Message(_) => (),
    }

    Ok(())
}

fn get_dir(
    url: &str,
    agent: &Agent,
    path: &Path,
    token: Option<&str>,
) -> Result<(), Box<dyn Error>> {
    let resp = build_request(url, agent, token)?;

    match resp {
        ApiResponse::Object(obj) => {
            write_file(&obj, path, agent, token)?;
        }

        ApiResponse::Array(arr) => {
            for obj in arr {
                if obj.object_type == "dir" {
                    let next_path = path.join(&obj.name);
                    if !next_path.exists() {
                        fs::create_dir_all(&next_path)?;
                    }
                    get_dir(&obj.url, agent, &next_path, token)?;
                } else {
                    write_file(&obj, path, agent, token)?;
                }
            }
        }

        ApiResponse::Message(_) => (),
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
            let new_path = root_path.join(&obj.name);

            let mut req = agent.get(download_url);

            if let Some(t) = token {
                req = req.header("Authorization", format!("token {t}"));
            }

            let mut res = req.call()?;
            if !res.status().is_success() {
                return Err(
                    format!("Failed to download {}: HTTP {}", obj.name, res.status()).into(),
                );
            }

            let mut reader = res.body_mut().as_reader();
            let mut outfile = File::create(&new_path)?;
            io::copy(&mut reader, &mut outfile)?;

            log::info!("{}", format!("+ {}", obj.name).green());

            Ok(())
        }
        None => Err("Could not get the download link!".into()),
    }
}
