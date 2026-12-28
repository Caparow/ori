use super::{
    App, ErrorCode, Layer, Mode, PageAction, PageRequest, Picker, Query, Reply, TaskWrite,
    into_arguments, list_identity,
};
use crate::tui::{
    command::{Command, Navigation, SECTIONS},
    form::Editor,
    service::ServiceError,
};
use anyhow::Result;
use serde_json::{Value, json};
use std::time::Instant;

pub(in crate::tui) fn sections(app: &App) -> [(&'static str, Command); 6] {
    SECTIONS.map(|(all, project, command)| {
        (
            if app.loc.project.is_some() {
                project
            } else {
                all
            },
            command,
        )
    })
}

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
    pub picker: Picker,
}

impl Commands {
    pub fn labels(&self) -> impl ExactSizeIterator<Item = &str> {
        self.matches.iter().map(|&i| self.choices[i].0.as_str())
    }

    pub fn edit(&mut self, edit: impl FnOnce(&mut Editor)) {
        let before = self.editor.value.clone();
        edit(&mut self.editor);
        if self.editor.value == before {
            return;
        }
        self.selected = 0;
        self.picker.edit();
        self.filter();
    }
    fn filter(&mut self) {
        self.choices
            .retain(|(_, target)| !matches!(target, Destination::Task(_)));
        let query = self.editor.value.trim().to_lowercase();
        self.matches = self
            .choices
            .iter()
            .enumerate()
            .filter_map(|(index, (label, _))| {
                query
                    .split_whitespace()
                    .all(|word| label.to_lowercase().contains(word))
                    .then_some(index)
            })
            .collect();
    }
    fn identities(&self) -> impl Iterator<Item = Value> + '_ {
        self.matches.iter().map(|&i| match &self.choices[i].1 {
            Destination::Task(row) => list_identity(row),
            _ => json!(i),
        })
    }

    pub fn step(&mut self, delta: isize) {
        self.picker
            .step(&mut self.selected, self.matches.len(), delta);
    }
}

impl App {
    pub(super) fn open_commands(&mut self) {
        let mut choices = sections(self)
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
        self.commands = Some(Commands {
            editor: Editor::default(),
            selected: 0,
            matches: (0..choices.len()).collect(),
            choices,
            picker: Picker::default(),
        });
        self.set_layer(Layer::Commands, true);
        self.more_choices();
    }

    fn picker_at(&self, layer: Layer) -> Option<&Picker> {
        match layer {
            Layer::Commands => Some(&self.commands.as_ref()?.picker),
            Layer::Actions => Some(&self.link_choices()?.picker),
            Layer::Form => match &self.mode {
                Mode::Form(f) if f.is_write(TaskWrite::Move) || f.is_write(TaskWrite::Link) => {
                    Some(&f.task.as_ref()?.picker)
                }
                _ => None,
            },
            _ => None,
        }
    }
    pub(super) fn picker_mut(&mut self) -> Option<&mut Picker> {
        self.picker_mut_at(self.top_layer())
    }
    pub(super) fn picker_mut_at(&mut self, layer: Layer) -> Option<&mut Picker> {
        match layer {
            Layer::Commands => Some(&mut self.commands.as_mut()?.picker),
            Layer::Actions => Some(&mut self.link_choices.as_mut()?.picker),
            Layer::Form => match &mut self.mode {
                Mode::Form(f) if f.is_write(TaskWrite::Move) || f.is_write(TaskWrite::Link) => {
                    Some(&mut f.task.as_mut()?.picker)
                }
                _ => None,
            },
            _ => None,
        }
    }
    pub(in crate::tui) fn picker_deadline(&self) -> Option<Instant> {
        self.picker_at(self.top_layer())?.due
    }
    pub(in crate::tui) fn request_choices(&mut self, now: Instant) {
        if self.picker_deadline().is_some_and(|due| due <= now) {
            self.more_choices();
        }
    }
    pub(in crate::tui) fn more_choices(&mut self) {
        let select_added = self.top_layer() != Layer::Actions || self.load_more_focused();
        self.load_choices(self.top_layer(), PageAction { select_added });
    }
    fn load_choices(&mut self, layer: Layer, action: PageAction) {
        let Some(picker) = self.picker_at(layer) else {
            return;
        };
        if picker.request.is_some() {
            return;
        }
        let query = match layer {
            Layer::Actions => {
                let links = self.link_choices().unwrap();
                picker.query(
                    "task_links",
                    json!({"project":links.project,"task":links.owner["id"]}),
                )
            }
            Layer::Form if matches!(&self.mode, Mode::Form(f) if f.is_write(TaskWrite::Link)) => {
                let Mode::Form(form) = &self.mode else {
                    unreachable!()
                };
                let task = form.task.as_ref().unwrap();
                let target = task.link_target.as_ref().expect("pending link target");
                Query::Operation {
                    name: "task_show".into(),
                    args: into_arguments(json!({"project":task.record["project"],"task":target})),
                    edit_fields: Some(&["/title"]),
                }
            }
            Layer::Commands | Layer::Form => {
                let mut args = json!({"view":"current"});
                let words = if layer == Layer::Commands {
                    args["all"] = true.into();
                    &self.commands.as_ref().unwrap().editor.value
                } else {
                    let Mode::Form(f) = &self.mode else {
                        unreachable!()
                    };
                    args["project"] = json!(f.fields[0].input.value);
                    args["exclude_decisions"] = true.into();
                    &f.fields[1].input.value
                };
                if !words.trim().is_empty() {
                    args["words"] = json!(words);
                }
                picker.query("task_list", args)
            }
            _ => return,
        };
        let id = self.background(query);
        let picker = self.picker_mut_at(layer).expect("mounted picker");
        picker.due = None;
        picker.request = Some(PageRequest { target: id, action });
    }

    pub(super) fn accept_choices(
        &mut self,
        id: u64,
        result: Result<Reply>,
    ) -> Option<Result<Reply>> {
        let Some((layer, request)) = self.layers.iter().copied().find_map(|layer| {
            let request = self.picker_at(layer)?.request.as_ref()?;
            (request.target == id).then_some((layer, request))
        }) else {
            return Some(result);
        };
        let action = request.action;
        if layer == Layer::Form
            && let Mode::Form(form) = &mut self.mode
            && form.is_write(TaskWrite::Link)
        {
            let task = form.task.as_mut().unwrap();
            task.picker.request = None;
            let target = task.link_target.take().expect("requested link target");
            match result {
                Ok(Reply::Data(row))
                    if row["id"] == target && row["project"] == task.record["project"] =>
                {
                    task.candidates.push(row);
                }
                Ok(Reply::Data(_)) => {
                    task.picker.error = Some(format!("Different task returned for {target}"))
                }
                Ok(_) => unreachable!("link target response"),
                Err(error) if super::disconnected(error.as_ref()) => {
                    self.read_unreachable(false);
                    return None;
                }
                Err(error)
                    if error
                        .downcast_ref::<ServiceError>()
                        .is_some_and(|e| e.code == Some(ErrorCode::NotFound)) => {}
                Err(error) => task.picker.error = Some(format!("{target}: {error:#}")),
            }
            task.attempted_links.insert(target);
            if form.advance_link_target() {
                self.load_choices(layer, action);
            }
            return None;
        }
        if let Err(error) = &result
            && super::disconnected(error.as_ref())
        {
            let picker = self.picker_mut_at(layer).expect("mounted picker");
            picker.request = None;
            let more = picker.more();
            self.read_unreachable(more);
            return None;
        }
        let keep_more = |picker: &Picker, index: usize, count: usize| {
            !action.select_added && index == count && picker.more()
        };
        let again = match layer {
            Layer::Commands => {
                let menu = self.commands.as_mut().unwrap();
                let (rows, replace) = menu.picker.receive(result)?;
                let on_more = keep_more(&menu.picker, menu.selected, menu.matches.len());
                let (replace, again) = menu.picker.page_update(replace, rows.is_empty());
                let old = replace.then(|| menu.identities().collect());
                if replace {
                    menu.filter();
                }
                let start = menu.choices.len();
                menu.choices.extend(rows.into_iter().map(|item| {
                    let project = item["project"].as_str().expect("task project");
                    let id = item["id"].as_str().expect("task ID");
                    let title = item["title"].as_str().expect("task title");
                    let label = super::project_label(&self.labels, project);
                    (format!("{id} · {title} · {label}"), Destination::Task(item))
                }));
                menu.matches.extend(start..menu.choices.len());
                if replace || on_more {
                    menu.selected = menu.picker.restore(
                        old,
                        menu.selected,
                        menu.identities().collect(),
                        on_more,
                    );
                }
                menu.step(0);
                again
            }
            Layer::Form => {
                let Mode::Form(form) = &mut self.mode else {
                    unreachable!()
                };
                let count = form.parent_matches().count();
                let task = form.task.as_mut().unwrap();
                let (rows, replace) = task.picker.receive(result)?;
                let selected = task.parent_index;
                let on_more = keep_more(&task.picker, selected, count);
                let empty = !rows.iter().any(|row| form.matches_parent(row));
                let (replace, again) = form
                    .task
                    .as_mut()
                    .unwrap()
                    .picker
                    .page_update(replace, empty);
                let old = replace.then(|| form.parent_matches().map(list_identity).collect());
                if replace {
                    form.task.as_mut().unwrap().candidates.clear();
                }
                if !empty {
                    form.task.as_mut().unwrap().candidates.extend(rows);
                }
                if replace || on_more {
                    let rows = form.parent_matches().map(list_identity).collect();
                    let task = form.task.as_mut().unwrap();
                    task.parent_index = task.picker.restore(old, selected, rows, on_more);
                }
                form.move_parent(0);
                again
            }
            Layer::Actions => {
                let choices = self.link_choices.as_mut().unwrap();
                let (rows, replace) = choices.picker.receive(result)?;
                let on_more = keep_more(&choices.picker, choices.selected, choices.links.len());
                let (replace, again) = choices.picker.page_update(replace, rows.is_empty());
                let old = replace.then(|| choices.links.iter().map(super::link_identity).collect());
                if replace {
                    choices.links.clear();
                }
                choices.links.extend(rows);
                choices.selected = choices.picker.restore(
                    old,
                    choices.selected,
                    choices.links.iter().map(super::link_identity).collect(),
                    on_more,
                );
                again
            }
            _ => unreachable!(),
        };
        if again {
            self.load_choices(layer, action);
        }
        None
    }
    pub fn close_commands(&mut self) {
        self.commands = None;
        self.set_layer(Layer::Commands, false);
    }
    pub fn run_command(&mut self, index: usize) -> Result<()> {
        let menu = self.commands.as_mut().expect("commands layer");
        let Some(&index) = menu.matches.get(index) else {
            if menu.picker.more() {
                menu.picker.select(&mut menu.selected, index);
                self.more_choices();
            }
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
