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

    let hostname = host.split(':').next().unwrap_or("");
    if hostname != "github.com" && hostname != "www.github.com" {
        return Err(format!("Invalid URL: expected github.com host, got '{host}'").into());
    }

    let clean_path = rest.split(['?', '#']).next().unwrap_or("");
    Ok(format!("/{clean_path}"))
}

pub fn parse_path(path: &str, clone_path: Option<String>) -> Result<Directory, Box<dyn Error>> {
    let patterns: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();

    if patterns.len() < 2 {
        return Err("Error parsing URL: expected github.com/<owner>/<repo>".into());
    }

    // patterns[2] is "tree" or "blob" when a ref/subpath is present; patterns[3..] holds "<ref>/<subpath...>"
    let ref_and_path = if patterns.len() > 3 && (patterns[2] == "tree" || patterns[2] == "blob") {
        patterns[3..].join("/")
    } else {
        String::new()
    };

    let data = Directory {
        username: patterns[0].to_string(),
        repository: patterns[1].to_string(),
        branch: ref_and_path,
        root: patterns
            .last()
            .map_or_else(|| patterns[1].to_string(), |r| (*r).to_string()),
        path: String::new(),
        clone_path,
    };

    Ok(data)
}
