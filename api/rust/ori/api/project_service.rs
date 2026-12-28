

pub trait ProjectService {
    async fn project_add(&self, arg: crate::ori::api::projectservice::projectadd::input::In) -> Result<crate::ori::api::projectservice::projectadd::out::Out, crate::ori::api::projectservice::projectadd::err::Err>;
    async fn project_remove(&self, arg: crate::ori::api::projectservice::projectremove::input::In) -> Result<crate::ori::api::projectservice::projectremove::out::Out, crate::ori::api::projectservice::projectremove::err::Err>;
    async fn project_resolve(&self, arg: crate::ori::api::projectservice::projectresolve::input::In) -> Result<crate::ori::api::projectservice::projectresolve::out::Out, crate::ori::api::projectservice::projectresolve::err::Err>;
    async fn project_list(&self, arg: crate::ori::api::projectservice::projectlist::input::In) -> Result<crate::ori::api::projectservice::projectlist::out::Out, crate::ori::api::projectservice::projectlist::err::Err>;
    async fn project_status(&self, arg: crate::ori::api::projectservice::projectstatus::input::In) -> Result<crate::ori::api::projectservice::projectstatus::out::Out, crate::ori::api::projectservice::projectstatus::err::Err>;
}