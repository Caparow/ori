

pub trait TaskService {
    async fn task_add(&self, arg: crate::ori::api::taskservice::taskadd::input::In) -> Result<crate::ori::api::taskservice::taskadd::out::Out, crate::ori::api::taskservice::taskadd::err::Err>;
    async fn task_show(&self, arg: crate::ori::api::taskservice::taskshow::input::In) -> Result<crate::ori::api::taskservice::taskshow::out::Out, crate::ori::api::taskservice::taskshow::err::Err>;
    async fn task_context(&self, arg: crate::ori::api::taskservice::taskcontext::input::In) -> Result<crate::ori::api::taskservice::taskcontext::out::Out, crate::ori::api::taskservice::taskcontext::err::Err>;
    async fn task_list(&self, arg: crate::ori::api::taskservice::tasklist::input::In) -> Result<crate::ori::api::taskservice::tasklist::out::Out, crate::ori::api::taskservice::tasklist::err::Err>;
    async fn task_projects(&self, arg: crate::ori::api::taskservice::taskprojects::input::In) -> Result<crate::ori::api::taskservice::taskprojects::out::Out, crate::ori::api::taskservice::taskprojects::err::Err>;
    async fn task_tags(&self, arg: crate::ori::api::taskservice::tasktags::input::In) -> Result<crate::ori::api::taskservice::tasktags::out::Out, crate::ori::api::taskservice::tasktags::err::Err>;
    async fn task_update(&self, arg: crate::ori::api::taskservice::taskupdate::input::In) -> Result<crate::ori::api::taskservice::taskupdate::out::Out, crate::ori::api::taskservice::taskupdate::err::Err>;
    async fn task_update_bulk(&self, arg: crate::ori::api::taskservice::taskupdatebulk::input::In) -> Result<crate::ori::api::taskservice::taskupdatebulk::out::Out, crate::ori::api::taskservice::taskupdatebulk::err::Err>;
    async fn task_delete(&self, arg: crate::ori::api::taskservice::taskdelete::input::In) -> Result<crate::ori::api::taskservice::taskdelete::out::Out, crate::ori::api::taskservice::taskdelete::err::Err>;
    async fn task_note(&self, arg: crate::ori::api::taskservice::tasknote::input::In) -> Result<crate::ori::api::taskservice::tasknote::out::Out, crate::ori::api::taskservice::tasknote::err::Err>;
    async fn task_log(&self, arg: crate::ori::api::taskservice::tasklog::input::In) -> Result<crate::ori::api::taskservice::tasklog::out::Out, crate::ori::api::taskservice::tasklog::err::Err>;
    async fn task_history(&self, arg: crate::ori::api::taskservice::taskhistory::input::In) -> Result<crate::ori::api::taskservice::taskhistory::out::Out, crate::ori::api::taskservice::taskhistory::err::Err>;
    async fn task_move(&self, arg: crate::ori::api::taskservice::taskmove::input::In) -> Result<crate::ori::api::taskservice::taskmove::out::Out, crate::ori::api::taskservice::taskmove::err::Err>;
    async fn task_archive(&self, arg: crate::ori::api::taskservice::taskarchive::input::In) -> Result<crate::ori::api::taskservice::taskarchive::out::Out, crate::ori::api::taskservice::taskarchive::err::Err>;
    async fn task_reopen(&self, arg: crate::ori::api::taskservice::taskreopen::input::In) -> Result<crate::ori::api::taskservice::taskreopen::out::Out, crate::ori::api::taskservice::taskreopen::err::Err>;
    async fn task_link(&self, arg: crate::ori::api::taskservice::tasklink::input::In) -> Result<crate::ori::api::taskservice::tasklink::out::Out, crate::ori::api::taskservice::tasklink::err::Err>;
    async fn task_unlink(&self, arg: crate::ori::api::taskservice::taskunlink::input::In) -> Result<crate::ori::api::taskservice::taskunlink::out::Out, crate::ori::api::taskservice::taskunlink::err::Err>;
    async fn task_links(&self, arg: crate::ori::api::taskservice::tasklinks::input::In) -> Result<crate::ori::api::taskservice::tasklinks::out::Out, crate::ori::api::taskservice::tasklinks::err::Err>;
    async fn task_read(&self, arg: crate::ori::api::taskservice::taskread::input::In) -> Result<crate::ori::api::taskservice::taskread::out::Out, crate::ori::api::taskservice::taskread::err::Err>;
}