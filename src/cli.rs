use anyhow::{Context, Result};
use clap::{
    Parser, Subcommand,
    builder::{PathBufValueParser, TypedValueParser},
};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::{
    io::{self, Read},
    path::PathBuf,
};

#[derive(Parser)]
#[command(
    version,
    about = "Manage project task ledgers",
    after_help = "Additional commands:\n  init [PATH]    Register a project (alias for project add).\n  status         Show daemon status, links and workspace counts.\n\nLedger commands: recap, timeline, project, task, search, artifact, flow.\nRun ori GROUP --help for operations. Bare ori displays workspace status."
)]
pub struct Cli {
    #[arg(long, default_value_t = crate::daemon::DEFAULT_PORT, global = true)]
    pub port: u16,
    #[arg(long, global = true)]
    pub project: Option<PathBuf>,
    #[command(subcommand)]
    pub command: Command,
}
#[derive(Subcommand)]
pub enum Command {
    /// Run the local HTTP daemon.
    Serve {
        #[command(flatten)]
        search: crate::search::SearchOptions,
        /// Extra daemon artifact input directory (absolute path). Repeatable; also reads ORI_ARTIFACT_ROOTS (absolute paths).
        #[arg(
            long = "allow-artifact-root",
            value_name = "PATH",
            value_parser = PathBufValueParser::new().try_map(artifact_root)
        )]
        artifact_roots: Vec<PathBuf>,
    },
    /// Open the interactive ledger workbench.
    Tui {
        path: Option<PathBuf>,
        #[arg(long,value_enum,default_value_t=crate::tui::Theme::Terminal)]
        theme: crate::tui::Theme,
    },
    /// Inspect MCP tools or call one with JSON arguments.
    Mcp {
        #[command(subcommand)]
        command: McpCommand,
    },
}
fn artifact_root(path: PathBuf) -> Result<PathBuf> {
    anyhow::ensure!(
        path.is_absolute(),
        "--allow-artifact-root {} must be an absolute path",
        path.display()
    );
    Ok(path)
}
#[derive(Subcommand)]
pub enum McpCommand {
    Tools,
    Call {
        tool: String,
        #[arg(default_value="{}",value_parser=json_input::<Map<String,Value>>)]
        arguments: Map<String, Value>,
    },
}
pub fn json_input<T: DeserializeOwned>(s: &str) -> Result<T> {
    if s == "-" {
        let mut text = String::new();
        io::stdin().read_to_string(&mut text)?;
        Ok(serde_json::from_str(&text).context("invalid JSON input")?)
    } else {
        Ok(serde_json::from_str(s).context("invalid JSON argument")?)
    }
}

#[test]
fn serve_rejects_a_relative_artifact_root_flag() {
    let parse = |root| Cli::try_parse_from(["ori", "serve", "--allow-artifact-root", root]);
    assert!(parse("/absolute/dir").is_ok());
    let error = parse("relative/dir")
        .err()
        .expect("accepted a relative root");
    assert!(
        error
            .to_string()
            .contains("--allow-artifact-root relative/dir must be an absolute path"),
        "{error}"
    );
}
