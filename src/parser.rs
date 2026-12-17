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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_url_accepts_github_and_strips_query_and_fragment() {
        let parsed =
            parse_url("  https://github.com/ddCeka/yanked/tree/main/src?tab=readme#top  ").unwrap();
        assert_eq!(parsed, "/ddCeka/yanked/tree/main/src");

        let www = parse_url("http://www.github.com/ddCeka/yanked").unwrap();
        assert_eq!(www, "/ddCeka/yanked");
    }

    #[test]
    fn parse_url_rejects_invalid_scheme_or_host() {
        assert!(parse_url("github.com/ddCeka/yanked").is_err());
        assert!(parse_url("https://gitlab.com/ddCeka/yanked").is_err());
        assert!(parse_url("https://github.com").is_err());
    }

    #[test]
    fn parse_path_handles_root_repo_branch_and_subpath() {
        let root_repo = parse_path("/ddCeka/yanked/", None).unwrap();
        assert_eq!(root_repo.username, "ddCeka");
        assert_eq!(root_repo.repository, "yanked");
        assert_eq!(root_repo.branch, "");
        assert_eq!(root_repo.root, "yanked");

        let branch_only = parse_path("/ddCeka/yanked/tree/dev", None).unwrap();
        assert_eq!(branch_only.branch, "dev");
        assert_eq!(branch_only.root, "dev");

        let slash_branch = parse_path(
            "/ddCeka/yanked/tree/feat/new-ui/src/main.rs",
            Some("out".into()),
        )
        .unwrap();
        assert_eq!(slash_branch.branch, "feat/new-ui/src/main.rs");
        assert_eq!(slash_branch.root, "main.rs");
        assert_eq!(slash_branch.clone_path.as_deref(), Some("out"));
    }

    #[test]
    fn parse_path_rejects_incomplete_paths() {
        assert!(parse_path("/ddCeka", None).is_err());
        assert!(parse_path("/", None).is_err());
    }
}
