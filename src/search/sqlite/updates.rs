use std::{
    collections::{HashSet, VecDeque},
    sync::{Mutex, mpsc},
};

pub(super) const MAX_NOTICES: usize = 256;

#[derive(Default)]
pub(super) struct Notices {
    pub(super) registry: bool,
    pub(super) projects: HashSet<String>,
    pub(super) files: VecDeque<i64>,
}

pub(super) struct Updates {
    pub(super) notices: Mutex<Notices>,
    pub(super) index: mpsc::SyncSender<()>,
    pub(super) vectors: Option<mpsc::SyncSender<()>>,
}

impl crate::search::ChangeListener for Updates {
    fn registry_changed(&self) {
        self.notices.lock().unwrap().registry = true;
        let _ = self.index.try_send(());
    }
    fn changed(&self, project: &str) {
        let mut notices = self.notices.lock().unwrap();
        if notices.projects.len() < MAX_NOTICES {
            notices.projects.insert(project.to_owned());
        }
        let _ = self.index.try_send(());
    }
}

impl Updates {
    pub(super) fn new() -> (Self, mpsc::Receiver<()>) {
        let (index, wake) = mpsc::sync_channel(1);
        (
            Self {
                index,
                notices: Mutex::default(),
                vectors: None,
            },
            wake,
        )
    }
    pub(super) fn recheck(&self, id: i64) {
        let mut notices = self.notices.lock().unwrap();
        if notices.files.len() < MAX_NOTICES && !notices.files.contains(&id) {
            notices.files.push_back(id);
            let _ = self.index.try_send(());
        }
    }
    pub(super) fn vectors(&self) {
        if let Some(signal) = &self.vectors {
            let _ = signal.try_send(());
        }
    }
    pub(super) fn stop(&self) {
        let _ = self.index.try_send(());
        self.vectors();
    }
}
