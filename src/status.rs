use crate::{
    error::OriError,
    rpc_client::{Http, TransportError, Unreachable, json_only},
};
use anyhow::Result;
use ori_api::{
    baboon_runtime::BaboonCodecContext,
    ori::api::{
        Failure, project_service_client::ProjectServiceClient, projectservice::projectstatus,
        status_service_client::StatusServiceClient, statusservice::settings,
    },
};
use serde::Serialize;
use std::io::{self, Write};

#[derive(Serialize)]
struct Projects {
    registered: usize,
    readable: usize,
}

#[derive(Serialize)]
struct Counts {
    open_root_tasks: i64,
    open_decisions: i64,
    running_flows: i64,
}

#[derive(Serialize)]
struct Status {
    cli_version: &'static str,
    daemon: &'static str,
    semantic_search: bool,
    portal: String,
    mcp: String,
    baboon_http: String,
    baboon_ws: String,
    projects: Projects,
    counts_complete: bool,
    counts: Option<Counts>,
}

fn refusal(status: reqwest::StatusCode, envelope: Result<Failure>) -> TransportError {
    match envelope {
        Ok(failure) => match serde_json::from_value::<OriError>(
            failure.to_json_value().expect("generated failure"),
        ) {
            Ok(error) => error.into(),
            Err(_) => format!("{}: {}\n{}", failure.code, failure.message, failure.fix).into(),
        },
        Err(_) if status == reqwest::StatusCode::SERVICE_UNAVAILABLE => Unreachable.into(),
        Err(error) => error.context(format!("Ori returned HTTP {status}")).into(),
    }
}

impl Status {
    async fn read(port: u16) -> Result<Self> {
        let http = Http::new(port);
        let ctx = BaboonCodecContext::Compact;
        let client = StatusServiceClient::new(json_only, http.json(refusal), ctx.clone());
        let projects = ProjectServiceClient::new(json_only, http.json(refusal), ctx);
        let error = |error: Box<dyn std::error::Error>| -> anyhow::Error {
            if error.is::<Unreachable>() {
                return OriError::unreachable(port).into();
            }
            match error.downcast::<OriError>() {
                Ok(error) => (*error).into(),
                Err(error) => anyhow::anyhow!("{error}"),
            }
        };
        let settings = client
            .settings_json(settings::input::In {})
            .await
            .map_err(error)?;
        let page = projects
            .project_status_json(projectstatus::input::In {
                all: Some(true),
                limit: Some(1),
                cursor: None,
                priorities: None,
                project: None,
            })
            .await
            .map_err(error)?;
        let registered = page.projects.len();
        let readable = page.projects.iter().filter(|p| p.error.is_none()).count();
        let counts = Counts {
            open_root_tasks: page.counts.open_tasks,
            open_decisions: page.counts.open_decisions,
            running_flows: page.counts.running_flows,
        };
        Ok(Self {
            cli_version: env!("CARGO_PKG_VERSION"),
            daemon: "online",
            semantic_search: settings.semantic_search,
            portal: format!("{}/", http.origin),
            mcp: format!("{}{}", http.origin, crate::daemon::MCP),
            baboon_http: format!("{}/api/", http.origin),
            baboon_ws: format!("ws://{}{}", crate::daemon::address(port), crate::daemon::WS),
            projects: Projects {
                registered,
                readable,
            },
            counts_complete: page.counts_complete,
            counts: (page.counts_complete || readable > 0).then_some(counts),
        })
    }

    fn write(&self, mut out: impl Write) -> io::Result<()> {
        writeln!(out, "Ori CLI {}   Daemon {}", self.cli_version, self.daemon)?;
        writeln!(out, "Portal           {}", self.portal)?;
        writeln!(out, "MCP              {}", self.mcp)?;
        writeln!(out, "Baboon HTTP      {}", self.baboon_http)?;
        writeln!(out, "Baboon WS        {}", self.baboon_ws)?;
        writeln!(
            out,
            "Semantic search  {}",
            if self.semantic_search { "on" } else { "off" }
        )?;
        writeln!(
            out,
            "Projects         {} of {} readable",
            self.projects.readable, self.projects.registered
        )?;
        if !self.counts_complete {
            writeln!(
                out,
                "Partial workspace. Counts cover readable projects only."
            )?;
        }
        match &self.counts {
            Some(counts) => {
                writeln!(out, "Open root tasks  {}", counts.open_root_tasks)?;
                writeln!(out, "Open decisions   {}", counts.open_decisions)?;
                writeln!(out, "Running flows    {}", counts.running_flows)
            }
            None => writeln!(out, "Workspace counts unavailable"),
        }
    }
}

pub(crate) async fn run(port: u16, json: bool) -> Result<()> {
    let status = Status::read(port).await?;
    let mut out = io::stdout().lock();
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(&status)?)?;
    } else {
        status.write(out)?;
    }
    Ok(())
}
