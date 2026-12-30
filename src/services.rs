// The Rust traits and clients share the same Baboon methods. Referencing both
// here makes a missing or renamed implementation a compile-time error.
macro_rules! declare {
    ($bind:ident) => {
        $bind! {
            StatusService { getVersionInfo, settings, streams }
            ProjectService { projectAdd, projectRemove, projectResolve, projectList, projectStatus }
            ActivityService { recap, timeline }
            TaskService {
                taskAdd, taskShow, taskContext, taskList, taskProjects, taskTags, taskUpdate, taskUpdateBulk,
                taskDelete, taskNote, taskLog, taskHistory,
                taskMove, taskArchive, taskReopen, taskLink, taskUnlink, taskLinks, taskRead
            }
            DecisionService { taskAnswer, taskDecisions }
            SearchService { searchQuery, searchRead }
            ArtifactService {
                artifactAdd, artifactLink, artifactUpdate, artifactList, artifactShow, artifactRead,
                artifactDelete, artifactRemove, artifactUploadBegin, artifactUploadChunk,
                artifactUploadStatus, artifactUploadFinish
            }
            FlowService {
                flowList, flowStatus, flowStart, flowStartPass, flowPause, flowAwait, flowResume, flowClose,
                flowBudgetAdopt, flowPassReserve, flowPassFinish, flowPassAdvance, flowPassAssertIdle
            }
        }
    };
}

pub(crate) use declare;

pub(crate) fn camel(name: &str) -> String {
    let mut words = name.split('_');
    let mut result = words.next().unwrap().to_owned();
    for word in words {
        result.push_str(&word[..1].to_ascii_uppercase());
        result.push_str(&word[1..]);
    }
    result
}
