use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(in crate::search) enum Backend {
    #[default]
    Sqlite,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, clap::ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub(in crate::search) enum Vectors {
    #[default]
    Off,
    Usearch,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, clap::Args)]
pub(crate) struct SearchOptions {
    /// Select the local search engine.
    #[arg(long = "search-engine", value_enum, default_value_t)]
    pub(in crate::search) engine: Backend,
    /// Enable local semantic search with usearch.
    #[arg(long = "search-vectors", value_enum, default_value_t)]
    pub(in crate::search) vectors: Vectors,
}

impl SearchOptions {
    /// Fix text for a semantic query or portal setting while vectors are off.
    pub(crate) const SEMANTIC_FIX: &str =
        "Restart the daemon with `ori serve --search-vectors usearch`.";

    pub(crate) fn semantic(&self) -> bool {
        self.vectors == Vectors::Usearch
    }
}
