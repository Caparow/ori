

pub trait StatusService {
    async fn get_version_info(&self, arg: crate::ori::api::statusservice::getversioninfo::input::In) -> Result<crate::ori::api::statusservice::getversioninfo::out::Out, crate::ori::api::statusservice::getversioninfo::err::Err>;
    async fn settings(&self, arg: crate::ori::api::statusservice::settings::input::In) -> Result<crate::ori::api::statusservice::settings::out::Out, crate::ori::api::statusservice::settings::err::Err>;
    async fn streams(&self, arg: crate::ori::api::statusservice::streams::input::In) -> Result<crate::ori::api::statusservice::streams::out::Out, crate::ori::api::statusservice::streams::err::Err>;
}