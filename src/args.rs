use clap::{ArgAction, Parser};

#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Download GitHub directories/files",
    help_template = "\
{before-help}\n{name} {version}\n

{about-with-newline}
{usage-heading}\n  {usage}

{all-args}{after-help}
"
)]
pub struct CommandArgs {
    #[arg(
        value_delimiter = ',',
        action = ArgAction::Set,
        num_args = 1,
        required_unless_present = "set_token",
    )]
    pub urls: Vec<String>,
    #[arg()]
    pub path: Option<String>,
    #[arg(short, long = "zip")]
    pub zipped: bool,
    #[arg(short, long)]
    pub quiet: bool,
    #[arg(long, value_name = "TOKEN")]
    pub set_token: Option<String>,
}
