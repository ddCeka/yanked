use clap::Parser;
use std::error::Error;
use std::process::ExitCode;
use yansi::{Condition, Paint};
use zip::result::ZipError;

pub mod args;
pub mod file_archiver;
pub mod output;
pub mod parser;
pub mod requests;

use crate::args::CommandArgs;
use crate::file_archiver::ZipArchiver;

fn main() -> ExitCode {
    let args = CommandArgs::parse();

    env_logger::Builder::from_default_env()
        .format_timestamp(None)
        .format_target(false)
        .format_level(false)
        .filter_level(if args.quiet {
            log::LevelFilter::Warn
        } else {
            log::LevelFilter::Info
        })
        .parse_default_env()
        .init();

    const USE_COLOR: Condition = Condition(|| {
        if std::env::var_os("FORCE_COLOR").is_some() {
            true
        } else {
            std::env::var_os("NO_COLOR").is_none()
        }
    });

    yansi::whenever(Condition::cached((USE_COLOR)()));

    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            log::error!("{} {}", output::CROSS, err.to_string().red());
            ExitCode::FAILURE
        }
    }
}

fn run(args: &CommandArgs) -> Result<(), Box<dyn Error>> {
    if let Some(token) = &args.set_token {
        let path = requests::save_token(token)?;
        log::info!(
            "{} Saved GitHub token to {}",
            output::SPARKLES,
            path.display().to_string().green()
        );
        if args.urls.is_empty() {
            return Ok(());
        }
    }

    let url_count = args.urls.len();
    for (i, url) in args.urls.iter().enumerate() {
        log::info!(
            "{} Cloning {url:?}...",
            format!("[{}/{}]", i + 1, url_count + 1).bold().blue()
        );

        let steps = 3 + (if args.zipped { 2 } else { 0 });

        log::info!(
            "{} {} Validating url...",
            format!("[1/{steps}]").bold().yellow(),
            output::LOOKING_GLASS
        );

        let path = parser::parse_url(url)?;
        let data = parser::parse_path(&path, args.path.clone())?;

        log::info!(
            "{} {} Downloading...",
            format!("[2/{steps}]").bold().yellow(),
            output::TRUCK
        );

        requests::fetch_data(&data)?;
        log::info!(
            "{} {} Downloaded successfully.",
            format!("[3/{steps}]").bold().yellow(),
            output::SPARKLES
        );

        if args.zipped {
            log::info!(
                "{} {} Zipping...",
                format!("[4/{steps}]").bold().yellow(),
                output::PACKAGE
            );

            let dst_zip = format!("{}.zip", data.root);
            let zipper = ZipArchiver::new(&data.root, &dst_zip);
            match zipper.run() {
                Ok(_) => {
                    let src = std::path::Path::new(&data.root);
                    let cleanup = if src.is_dir() {
                        std::fs::remove_dir_all(src)
                    } else {
                        std::fs::remove_file(src)
                    };
                    if let Err(e) = cleanup {
                        log::warn!("Could not remove unarchived '{}': {e}", data.root);
                    }

                    log::info!(
                        "{} {} Zipped successfully.",
                        format!("[5/{steps}]").bold().yellow(),
                        output::SPARKLES
                    );
                }
                Err(ZipError::FileNotFound) => {
                    return Err("Failed to zip files".into());
                }
                Err(e) => {
                    return Err(e.into());
                }
            }
        }
    }

    log::info!(
        "{} Downloaded {:?} director{}.",
        format!("[{}/{}]", url_count + 1, url_count + 1)
            .bold()
            .blue(),
        url_count,
        if url_count == 1 { "y" } else { "ies" },
    );

    Ok(())
}
