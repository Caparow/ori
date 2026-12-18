use super::{SearchEngine, SearchSource, sqlite};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::{Arc, Weak},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Backend {
    #[default]
    Sqlite,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Vectors {
    #[default]
    Off,
    Usearch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, clap::Args)]
pub(crate) struct SearchOptions {
    /// Select the local search engine.
    #[arg(long = "search-engine", value_enum, default_value_t)]
    pub(super) engine: Backend,
    /// Enable local semantic search with usearch.
    #[arg(long = "search-vectors", value_enum, default_value_t)]
    pub(super) vectors: Vectors,
}

impl SearchOptions {
    /// Fix text for a semantic query or portal setting while vectors are off.
    pub(crate) const SEMANTIC_FIX: &str =
        "Restart the daemon with `ori serve --search-vectors usearch`.";

    pub(crate) fn semantic(&self) -> bool {
        self.vectors == Vectors::Usearch
    }

    pub(crate) fn factory(
        self,
    ) -> impl FnOnce(Weak<dyn SearchSource>, PathBuf) -> Arc<dyn SearchEngine> {
        match (self.engine, self.vectors) {
            (Backend::Sqlite, Vectors::Off | Vectors::Usearch) => {
                move |source, home| -> Arc<dyn SearchEngine> { sqlite::create(source, home, self) }
            }
        }
    }
}
