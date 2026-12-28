use super::options::{Backend, SearchOptions, Vectors};
use super::{SearchEngine, SearchSource, sqlite};
use std::{
    path::PathBuf,
    sync::{Arc, Weak},
};

impl SearchOptions {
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
