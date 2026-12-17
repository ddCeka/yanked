use clap::{ArgAction, Parser};

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Download GitHub directories/files",
    max_term_width = 80,
    help_template = "\
{before-help}{name} {version}

{about-with-newline}
{usage-heading}\n  {usage}

{all-args}{after-help}
"
)]
pub struct CommandArgs {
    /// GitHub URL(s), comma-delimited
    #[arg(
        value_delimiter = ',',
        action = ArgAction::Set,
        num_args = 1,
        required_unless_present = "set_token",
        long_help = "Single URL or multiple comma-delimited URLs for GitHub directories or files to download."
    )]
    pub urls: Vec<String>,

    /// Output directory path
    #[arg(
        conflicts_with = "zipped",
        long_help = "Specify the target output directory (defaults to current working directory)."
    )]
    pub path: Option<String>,

    /// Zip downloaded items
    #[arg(
        short,
        long = "zip",
        long_help = "Archive each downloaded directory or file into a .zip file."
    )]
    pub zipped: bool,

    /// Suppress progress logs
    #[arg(
        short,
        long,
        long_help = "Suppress informational progress logs and only show warnings or errors."
    )]
    pub quiet: bool,

    /// Save GitHub token
    #[arg(
        long,
        value_name = "TOKEN",
        long_help = "Save a GitHub personal access token to ~/.config/yanked/config.toml for higher rate limits and private repos."
    )]
    pub set_token: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn verify_cli_config() {
        CommandArgs::command().debug_assert();
    }
}
