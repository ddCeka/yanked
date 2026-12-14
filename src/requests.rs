use crate::parser::Directory;
use serde::Deserialize;
use std::{
    env,
    error::Error,
    fs::{self, File},
    io,
    path::Path,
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

    download(&url, &data.root, &data.clone_path)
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

fn build_request(url: &str, agent: &Agent) -> Result<ApiResponse, Box<dyn Error>> {
    let mut req = agent.get(url).header("User-Agent", "yanked-cli");

    if let Ok(token) = env::var("GITHUB_TOKEN") {
        req = req.header("Authorization", format!("token {token}"));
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
) -> Result<(), Box<dyn Error>> {
    let agent = create_agent();
    let path = Path::new("./");

    let response = build_request(url, &agent)?;

    match response {
        ApiResponse::Object(object) => match clone_path {
            Some(p) => {
                let path = Path::new(p);
                if !path.exists() {
                    fs::create_dir_all(path)?;
                }
                write_file(&object, path, &agent)?;
            }
            None => {
                write_file(&object, path, &agent)?;
            }
        },

        ApiResponse::Array(_) => match clone_path.as_deref() {
            Some(".") => {
                get_dir(url, &agent, path)?;
            }
            Some(p) => {
                let path = Path::new(p);
                if !path.exists() {
                    fs::create_dir_all(path)?;
                }
                get_dir(url, &agent, path)?;
            }
            None => {
                let next_path = path.join(project_root);
                if !next_path.exists() {
                    fs::create_dir_all(&next_path)?;
                }
                get_dir(url, &agent, &next_path)?;
            }
        },

        ApiResponse::Message(_) => (),
    }

    Ok(())
}

fn get_dir(url: &str, agent: &Agent, path: &Path) -> Result<(), Box<dyn Error>> {
    let resp = build_request(url, agent)?;

    match resp {
        ApiResponse::Object(obj) => {
            write_file(&obj, path, agent)?;
        }

        ApiResponse::Array(arr) => {
            for obj in arr {
                if obj.object_type == "dir" {
                    let next_path = path.join(&obj.name);
                    if !next_path.exists() {
                        fs::create_dir_all(&next_path)?;
                    }
                    get_dir(&obj.url, agent, &next_path)?;
                } else {
                    write_file(&obj, path, agent)?;
                }
            }
        }

        ApiResponse::Message(_) => (),
    }

    Ok(())
}

fn write_file(obj: &ApiObject, root_path: &Path, agent: &Agent) -> Result<(), Box<dyn Error>> {
    match &obj.download_url {
        Some(download_url) => {
            let new_path = root_path.join(&obj.name);

            let mut req = agent.get(download_url);

            if let Ok(token) = env::var("GITHUB_TOKEN") {
                req = req.header("Authorization", format!("token {token}"));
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
