mod bootstrap;
#[cfg(test)]
mod boundary_tests;
mod browser;
mod cli;
mod client_transfer;
mod daemon;
#[cfg(test)]
mod dependency_tests;
mod error;
mod export;
mod filesystem;
mod human;
mod ledger;
mod limits;
mod mcp;
mod native_cli;
mod native_client;
mod operations;
mod presentation;
mod records;
mod rpc;
mod rpc_client;
mod search;
mod services;
mod status;
mod storage_error;
mod store;
mod transport;
mod tui;
mod vocabulary;

use anyhow::{Result, ensure};
use clap::Parser;
use cli::{Cli, Command, McpCommand};
use std::io::{self, Write};

const TUI_WORKERS: usize = 2;

fn main() {
    if let Err(error) = execute() {
        let broken = error.chain().any(|cause| {
            cause
                .downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
                || cause
                    .downcast_ref::<serde_json::Error>()
                    .and_then(|e| e.io_error_kind())
                    == Some(io::ErrorKind::BrokenPipe)
        });
        if broken {
            return;
        }
        if let Some(e) = error.downcast_ref::<error::OriError>() {
            let code = serde_json::to_value(e.code).expect("error code serializes");
            eprintln!("{}: {}\n{}", code.as_str().unwrap(), e.message, e.fix);
        } else {
            eprintln!("error: {error:#}");
        }
        std::process::exit(2);
    }
}

fn execute() -> Result<()> {
    let argv: Vec<_> = std::env::args_os().collect();
    let mut runtime = tokio::runtime::Builder::new_multi_thread();
    runtime.enable_all();
    match native_cli::Native::parse(&argv) {
        Ok(Some(native)) => return runtime.build()?.block_on(native_client::run(native)),
        Ok(None) => {}
        Err(e) => {
            // A typed refusal from argument validation keeps its own code and fix.
            return Err(e
                .downcast::<error::OriError>()
                .unwrap_or_else(|e| {
                    error::OriError::invalid_input(
                        format!("{e:#}"),
                        "Use --help on the command to see its arguments.",
                    )
                })
                .into());
        }
    }
    let cli = Cli::try_parse_from(argv).unwrap_or_else(|error| error.exit());
    if matches!(cli.command, Command::Tui { .. }) {
        // Keep HTTP requests running while the terminal thread draws.
        runtime.worker_threads(TUI_WORKERS);
    }
    runtime.build()?.block_on(run(cli))
}

async fn run(cli: Cli) -> Result<()> {
    ensure!(
        cli.project.is_none()
            || matches!(
                cli.command,
                Command::Tui { .. }
                    | Command::Mcp {
                        command: McpCommand::Call { .. }
                    }
            ),
        "--project applies to tui and project-scoped calls"
    );
    let mcp = match cli.command {
        Command::Serve {
            search,
            artifact_roots,
        } => return bootstrap::serve(cli.port, search, artifact_roots).await,
        Command::Tui { path, theme } => {
            ensure!(
                path.is_none() || cli.project.is_none(),
                "specify project once"
            );
            return tui::run(cli.port, path.or(cli.project), theme).await;
        }
        Command::Mcp { command } => command,
    };
    match mcp {
        McpCommand::Tools => writeln!(
            io::stdout().lock(),
            "{}",
            serde_json::to_string_pretty(
                &native_client::connect(cli.port)
                    .await?
                    .list_all_tools()
                    .await?
            )?
        )?,
        McpCommand::Call {
            tool,
            mut arguments,
        } => {
            let op = operations::lookup(&tool).ok();
            let all = arguments.get("all") == Some(&serde_json::Value::Bool(true));
            if let Some(path) = cli.project {
                if arguments.contains_key("project") || all {
                    return Err(error::OriError::new(
                        error::ErrorCode::InvalidArgument,
                        "specify project once",
                    )
                    .into());
                }
                arguments.insert(
                    "project".into(),
                    serde_json::json!(std::path::absolute(path)?),
                );
            }
            if !arguments.contains_key("project") && !all && op.is_some_and(|op| op.has("project"))
            {
                if op.is_some_and(|op| op.handler == operations::Handler::Unregister) {
                    return Err(error::OriError::new(
                        error::ErrorCode::InvalidArgument,
                        "missing project",
                    )
                    .into());
                }
                arguments.insert(
                    "project".into(),
                    serde_json::json!(std::env::current_dir()?),
                );
            }
            let peer = native_client::connect(cli.port).await?;
            let result = native_client::call_tool(peer.peer(), &tool, arguments).await?;
            writeln!(
                io::stdout().lock(),
                "{}",
                serde_json::to_string_pretty(&result)?
            )?;
        }
    }
    Ok(())
}
