use super::{App, Layer, Query, Reply};
use crate::{
    operations::into_arguments,
    tui::{Command, Navigation, form::Editor},
};
use anyhow::{Context, Result};
use serde_json::{Value, json};

enum Destination {
    Command(Command),
    Project(String),
    Task(Value),
}

pub(in crate::tui) struct Commands {
    pub editor: Editor,
    pub selected: usize,
    choices: Vec<(String, Destination)>,
    matches: Vec<usize>,
    request: Option<u64>,
    pub error: Option<String>,
}

impl Commands {
    pub fn labels(&self) -> impl ExactSizeIterator<Item = &str> {
        self.matches.iter().map(|&i| self.choices[i].0.as_str())
    }

    pub fn edit(&mut self, edit: impl FnOnce(&mut Editor)) {
        edit(&mut self.editor);
        self.selected = 0;
        self.filter();
    }
    fn filter(&mut self) {
        let query = self.editor.value.trim().to_lowercase();
        self.matches = self
            .choices
            .iter()
            .enumerate()
            .filter_map(|(index, (label, _))| {
                label.to_lowercase().contains(&query).then_some(index)
            })
            .collect();
    }
    pub fn step(&mut self, delta: isize) {
        self.selected = self
            .selected
            .saturating_add_signed(delta)
            .min(self.matches.len().saturating_sub(1));
    }
}

impl App {
    pub(super) fn open_commands(&mut self) {
        let mut choices = crate::tui::bindings::sections(self)
            .into_iter()
            .map(|(label, command)| (label.to_owned(), Destination::Command(command)))
            .collect::<Vec<_>>();
        for (label, command) in [
            ("Search", Command::Search),
            ("New task", Command::Navigate(Navigation::NewProjectTask)),
            ("Register project", Command::Navigate(Navigation::Register)),
            ("Change theme", Command::Theme),
            ("Keyboard shortcuts", Command::Help),
        ] {
            choices.push((label.to_owned(), Destination::Command(command)));
        }
        if self.can_toggle_details() {
            let label = if self.details_visible {
                "Hide details pane"
            } else {
                "Show details pane"
            };
            choices.push((label.into(), Destination::Command(Command::ToggleDetails)));
        }
        choices.extend(self.projects.iter().map(|path| {
            (
                format!("{} · {path}", self.label(path)),
                Destination::Project(path.clone()),
            )
        }));
        let request = self.background(Query::WorkspaceTasks(into_arguments(
            json!({"all":true,"view":"current","limit":100}),
        )));
        self.commands = Some(Commands {
            editor: Editor::default(),
            selected: 0,
            matches: (0..choices.len()).collect(),
            choices,
            request: Some(request),
            error: None,
        });
        self.set_layer(Layer::Commands, true);
    }

    pub(super) fn accept_commands(
        &mut self,
        id: u64,
        result: Result<Reply>,
    ) -> Option<Result<Reply>> {
        if self
            .commands
            .as_ref()
            .is_none_or(|menu| menu.request != Some(id))
        {
            return Some(result);
        }
        let items = result.and_then(|reply| {
            let Reply::Data(mut page) = reply else {
                unreachable!("command task page")
            };
            let Value::Array(items) = page["items"].take() else {
                anyhow::bail!("Missing command tasks")
            };
            items
                .into_iter()
                .map(|item| {
                    let project = item["project"].as_str().context("Missing task project")?;
                    let id = item["id"].as_str().context("Missing task id")?;
                    let title = item["title"].as_str().context("Missing task title")?;
                    Ok((
                        format!("{id} · {title} · {}", self.label(project)),
                        Destination::Task(item),
                    ))
                })
                .collect::<Result<Vec<_>>>()
        });
        let menu = self.commands.as_mut().expect("matching command request");
        menu.request = None;
        match items {
            Ok(items) => menu.choices.extend(items),
            Err(error) => menu.error = Some(format!("Could not load active tasks. {error:#}")),
        }
        menu.filter();
        None
    }
    pub fn close_commands(&mut self) {
        self.commands = None;
        self.set_layer(Layer::Commands, false);
    }
    pub fn run_command(&mut self, index: usize) -> Result<()> {
        let menu = self.commands.as_mut().expect("commands layer");
        let Some(&index) = menu.matches.get(index) else {
            return Ok(());
        };
        let (_, target) = menu.choices.swap_remove(index);
        self.close_commands();
        match target {
            Destination::Command(command) => self.activate(command),
            Destination::Project(path) => {
                self.scope_tasks(Some(path));
                Ok(())
            }
            Destination::Task(task) => self.start_inspector(task),
        }
    }
}
