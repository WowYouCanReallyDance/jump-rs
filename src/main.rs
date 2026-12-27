mod cli;
mod commands;
mod config;
mod error;
mod fuzzy;
mod output;
mod paths;
mod shell;
mod store;

use std::path::Path;

use clap::{CommandFactory, Parser};

use cli::{Cli, Command};
use error::{AppError, AppResult};

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(err) = run(cli).await {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}

async fn run(cli: Cli) -> AppResult<()> {
    if let Some(command) = cli.command {
        return match command {
            Command::Init { shell } => {
                commands::init::run(shell);
                Ok(())
            }
            Command::Completion { shell } => {
                commands::completion::run(shell);
                Ok(())
            }
            Command::Complete { partial } => commands::complete::run(partial).await,
        };
    }

    let cfg = config::Config::load()?;
    let mut store = store::Store::load(&cfg.store_path()?).await?;

    if cli.list {
        return commands::list::run(&store);
    }

    if let Some(mut args) = cli.mark {
        let path = args.pop().expect("--mark 需要 TAG 与 PATH 两个参数");
        let tag = args.pop().expect("--mark 需要 TAG 与 PATH 两个参数");
        return commands::mark::run(&tag, Path::new(&path), &mut store, &cfg).await;
    }

    if let Some(tag) = cli.tag {
        return commands::jump::run(&tag, cli.selector.as_deref(), cli.print, &mut store, &cfg)
            .await;
    }

    let mut cmd = Cli::command();
    cmd.print_help().map_err(AppError::Io)?;
    println!();
    Ok(())
}
