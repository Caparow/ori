use anyhow::{bail, ensure};
use serde::Deserialize;
use std::collections::HashMap;
use tokio::{
    sync::mpsc,
    time::{Duration, sleep},
};

#[derive(Deserialize)]
pub(super) struct ProjectGeneration {
    pub project: String,
    generation: u64,
}

#[derive(Deserialize)]
struct SnapshotProject {
    project: String,
    #[serde(flatten)]
    state: ProjectState,
}
#[derive(Deserialize)]
#[serde(untagged)]
enum ProjectState {
    Available {
        generation: u64,
    },
    Unavailable {
        #[serde(rename = "error")]
        _error: crate::error::OriError,
    },
}
#[derive(Deserialize)]
struct Snapshot {
    projects: Vec<SnapshotProject>,
}

pub(super) enum Update {
    Offline(String),
    Online,
    Changed {
        project: String,
        generation: Option<u64>,
    },
}

pub(super) async fn follow(port: u16, updates: mpsc::Sender<Update>) {
    let client = reqwest::Client::builder()
        .no_proxy()
        .build()
        .expect("local SSE client");
    let mut known = HashMap::new();
    let mut failures = 0;
    let mut online = None;
    let url = format!("{}{}", crate::daemon::origin(port), crate::daemon::EVENTS);
    while !updates.is_closed() {
        let result = async {
            let mut stream = client.get(&url).send().await?.error_for_status()?;
            let mut line = Vec::new();
            let mut event = String::new();
            let mut data = String::new();
            while let Some(chunk) = stream.chunk().await? {
                for byte in chunk {
                    if byte != b'\n' {
                        line.push(byte);
                        continue;
                    }
                    let field = std::str::from_utf8(&line)?.trim_end_matches('\r');
                    if field.is_empty() {
                        match event.as_str() {
                            "snapshot" => {
                                let snapshot: Snapshot = serde_json::from_str(&data)?;
                                let current = snapshot
                                    .projects
                                    .into_iter()
                                    .map(|p| {
                                        (
                                            p.project,
                                            match p.state {
                                                ProjectState::Available { generation } => {
                                                    Some(generation)
                                                }
                                                ProjectState::Unavailable { .. } => None,
                                            },
                                        )
                                    })
                                    .collect::<HashMap<_, _>>();
                                if online.is_some() {
                                    for project in known.keys().chain(
                                        current.keys().filter(|key| !known.contains_key(*key)),
                                    ) {
                                        if known.get(project) != current.get(project) {
                                            updates
                                                .send(Update::Changed {
                                                    project: project.clone(),
                                                    generation: current
                                                        .get(project)
                                                        .copied()
                                                        .flatten(),
                                                })
                                                .await?;
                                        }
                                    }
                                }
                                known = current;
                                if online != Some(true) {
                                    updates.send(Update::Online).await?;
                                }
                                online = Some(true);
                                failures = 0;
                            }
                            "change" => {
                                let stamp: ProjectGeneration = serde_json::from_str(&data)?;
                                let changed = if stamp.generation
                                    == crate::records::REMOVED_GENERATION.unsigned_abs()
                                {
                                    known.remove(&stamp.project).is_some()
                                } else {
                                    known.insert(stamp.project.clone(), Some(stamp.generation))
                                        != Some(Some(stamp.generation))
                                };
                                if changed {
                                    updates
                                        .send(Update::Changed {
                                            project: stamp.project,
                                            generation: Some(stamp.generation),
                                        })
                                        .await?;
                                }
                            }
                            "unavailable" => {
                                let error: crate::error::OriError = serde_json::from_str(&data)?;
                                return Err(error.into());
                            }
                            "" => {}
                            other => bail!("Unknown Ori event {other}"),
                        }
                        data.clear();
                        event.clear();
                    } else if let Some(value) = field.strip_prefix("event:") {
                        event = value.trim_start().into();
                    } else if let Some(value) = field.strip_prefix("data:") {
                        data.push_str(value.strip_prefix(' ').unwrap_or(value));
                        data.push('\n');
                    }
                    line.clear();
                }
            }
            ensure!(line.is_empty(), "Incomplete event stream");
            anyhow::Ok(())
        }
        .await;
        if updates.is_closed() {
            return;
        }
        let seconds = [1, 2, 5, 10][failures.min(3)];
        {
            let disconnected = result
                .as_ref()
                .err()
                .and_then(|e| e.downcast_ref::<reqwest::Error>())
                .is_some_and(|e| e.is_connect());
            let message = if disconnected {
                format!(
                    "Ori is not running on {}. Start it with ori serve.",
                    crate::daemon::address(port)
                )
            } else if let Some(error) = result
                .as_ref()
                .err()
                .and_then(|e| e.downcast_ref::<crate::error::OriError>())
            {
                format!("Could not refresh live updates. {error}")
            } else {
                "Live updates disconnected.".into()
            };
            if updates
                .send(Update::Offline(format!(
                    "{message} Retrying in {seconds}s."
                )))
                .await
                .is_err()
            {
                return;
            }
            online = Some(false);
        }
        failures = (failures + 1).min(3);
        sleep(Duration::from_secs(seconds)).await;
    }
}
