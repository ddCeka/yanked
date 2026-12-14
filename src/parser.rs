use std::error::Error;

#[derive(Debug)]
pub struct Directory {
    pub root: String,
    pub branch: String,
    pub path: String,
    pub username: String,
    pub repository: String,
    pub clone_path: Option<String>,
}

pub fn parse_url(url: &str) -> Result<String, Box<dyn Error>> {
    let trimmed = url.trim();
    let without_scheme = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("http://"))
        .ok_or_else(|| format!("Invalid URL: missing http/https scheme in '{trimmed}'"))?;

    let (host, rest) = without_scheme
        .split_once('/')
        .ok_or_else(|| format!("Invalid URL: missing path in '{trimmed}'"))?;

    if host.is_empty() {
        return Err(format!("Invalid URL: empty host in '{trimmed}'").into());
    }

    let clean_path = rest.split(['?', '#']).next().unwrap_or("");
    Ok(format!("/{clean_path}"))
}

pub fn parse_path(path: &str, clone_path: Option<String>) -> Result<Directory, Box<dyn Error>> {
    let mut patterns: Vec<&str> = path.split('/').collect();
    if patterns.last() == Some(&"") {
        patterns.pop();
    }

    if patterns.len() < 3 {
        return Err("Error parsing URL".into());
    }

    let data = Directory {
        username: patterns[1].to_string(),
        repository: patterns[2].to_string(),
        branch: patterns
            .get(4)
            .map_or_else(String::new, |b| (*b).to_string()),
        root: patterns
            .last()
            .map_or_else(|| patterns[2].to_string(), |r| (*r).to_string()),
        path: if patterns.get(5).is_none() {
            String::new()
        } else {
            patterns[5..]
                .iter()
                .map(|i| format!("/{i}"))
                .collect::<String>()
        },
        clone_path,
    };

    Ok(data)
}
