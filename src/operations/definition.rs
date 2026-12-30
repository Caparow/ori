use serde_json::{Map, Value};

pub(crate) fn into_arguments(value: Value) -> Map<String, Value> {
    let Value::Object(args) = value else {
        unreachable!("object arguments")
    };
    args
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Effect {
    Read,
    Staging,
    Mutation,
    Transfer,
    Registration,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Handler {
    Register,
    Unregister,
    Resolve,
    Projects,
    Status,
    Timeline,
    Recap,
    Tasks,
    TaskProjects,
    TaskTags,
    Decisions,
    Move,
    TaskRead,
    Search,
    SearchRead,
    Work,
    Flow,
    Flows,
    Artifact,
    ArtifactTransfer,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Form {
    Flag,
    Positional,
    Repeat,
    EnumFlags,
    File,
    AuthorFlags,
    Rest,
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    String,
    Text,
    Path,
    Nullable,
    NullableEnum(&'static [&'static str]),
    Range(u64, u64),
    Bool,
    List,
    Records(&'static [Field]),
    EnumList(&'static [&'static str]),
    Author,
    Answer,
    Enum(&'static [&'static str]),
}

#[derive(Clone, Copy)]
pub(crate) struct Field {
    pub name: &'static str,
    pub description: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub nonempty: bool,
    pub cli: Form,
}
impl Field {
    pub fn is_text_change(&self) -> bool {
        matches!(self.kind, Kind::Nullable | Kind::NullableEnum(_))
    }

    pub(super) const fn optional(mut self) -> Self {
        self.required = false;
        self
    }
    pub(super) const fn change(mut self) -> Self {
        self.kind = match self.kind {
            Kind::Enum(values) => Kind::NullableEnum(values),
            _ => Kind::Nullable,
        };
        self.optional()
    }
    pub(super) const fn form(mut self, form: Form) -> Self {
        self.cli = form;
        self
    }
    pub(super) const fn nonempty(mut self) -> Self {
        self.nonempty = true;
        self
    }
    pub(super) const fn filter(mut self) -> Self {
        self.kind = match self.kind {
            Kind::Enum(values) => Kind::EnumList(values),
            Kind::Nullable | Kind::Text => Kind::List,
            _ => self.kind,
        };
        if matches!(self.kind, Kind::List | Kind::EnumList(_)) {
            self.cli = Form::Repeat;
            self.nonempty = true;
        }
        self.optional()
    }
    pub fn flag(&self) -> String {
        let key = if matches!(
            self.name,
            "options" | "targets" | "tags" | "add_tags" | "remove_tags" | "items"
        ) {
            self.name.strip_suffix('s').unwrap_or(self.name)
        } else {
            self.name
        };
        format!("--{}", key.replace('_', "-"))
    }
    pub fn enum_flags(&self) -> impl Iterator<Item = (&'static str, String)> {
        let values = match (self.cli, self.kind) {
            (Form::EnumFlags, Kind::Enum(v)) => v,
            _ => &[],
        };
        values.iter().map(move |&v| {
            (
                v,
                if self.name == "relation" {
                    format!("--{v}s")
                } else {
                    format!("--{v}")
                },
            )
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub(crate) enum Output {
    Project,
    RemovedProject,
    Resolution,
    Projects,
    Dashboard,
    Item,
    Updated,
    Deletion,
    Detail,
    TaskContext,
    Items,
    Tags,
    Events,
    Timeline,
    Log,
    Flow,
    PassTransition,
    Upload,
    Artifact,
    Bytes,
    TextPage,
    Matches,
}
pub(crate) struct Operation {
    pub name: &'static str,
    pub path: &'static [&'static str],
    pub description: &'static str,
    pub fields: &'static [Field],
    pub effect: Effect,
    pub handler: Handler,
    pub(crate) result: Output,
}
