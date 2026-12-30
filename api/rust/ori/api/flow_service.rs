

pub trait FlowService {
    async fn flow_list(&self, arg: crate::ori::api::flowservice::flowlist::input::In) -> Result<crate::ori::api::flowservice::flowlist::out::Out, crate::ori::api::flowservice::flowlist::err::Err>;
    async fn flow_status(&self, arg: crate::ori::api::flowservice::flowstatus::input::In) -> Result<crate::ori::api::flowservice::flowstatus::out::Out, crate::ori::api::flowservice::flowstatus::err::Err>;
    async fn flow_start(&self, arg: crate::ori::api::flowservice::flowstart::input::In) -> Result<crate::ori::api::flowservice::flowstart::out::Out, crate::ori::api::flowservice::flowstart::err::Err>;
    async fn flow_start_pass(&self, arg: crate::ori::api::flowservice::flowstartpass::input::In) -> Result<crate::ori::api::flowservice::flowstartpass::out::Out, crate::ori::api::flowservice::flowstartpass::err::Err>;
    async fn flow_pause(&self, arg: crate::ori::api::flowservice::flowpause::input::In) -> Result<crate::ori::api::flowservice::flowpause::out::Out, crate::ori::api::flowservice::flowpause::err::Err>;
    async fn flow_await(&self, arg: crate::ori::api::flowservice::flowawait::input::In) -> Result<crate::ori::api::flowservice::flowawait::out::Out, crate::ori::api::flowservice::flowawait::err::Err>;
    async fn flow_resume(&self, arg: crate::ori::api::flowservice::flowresume::input::In) -> Result<crate::ori::api::flowservice::flowresume::out::Out, crate::ori::api::flowservice::flowresume::err::Err>;
    async fn flow_close(&self, arg: crate::ori::api::flowservice::flowclose::input::In) -> Result<crate::ori::api::flowservice::flowclose::out::Out, crate::ori::api::flowservice::flowclose::err::Err>;
    async fn flow_budget_adopt(&self, arg: crate::ori::api::flowservice::flowbudgetadopt::input::In) -> Result<crate::ori::api::flowservice::flowbudgetadopt::out::Out, crate::ori::api::flowservice::flowbudgetadopt::err::Err>;
    async fn flow_pass_reserve(&self, arg: crate::ori::api::flowservice::flowpassreserve::input::In) -> Result<crate::ori::api::flowservice::flowpassreserve::out::Out, crate::ori::api::flowservice::flowpassreserve::err::Err>;
    async fn flow_pass_finish(&self, arg: crate::ori::api::flowservice::flowpassfinish::input::In) -> Result<crate::ori::api::flowservice::flowpassfinish::out::Out, crate::ori::api::flowservice::flowpassfinish::err::Err>;
    async fn flow_pass_advance(&self, arg: crate::ori::api::flowservice::flowpassadvance::input::In) -> Result<crate::ori::api::flowservice::flowpassadvance::out::Out, crate::ori::api::flowservice::flowpassadvance::err::Err>;
    async fn flow_pass_assert_idle(&self, arg: crate::ori::api::flowservice::flowpassassertidle::input::In) -> Result<crate::ori::api::flowservice::flowpassassertidle::out::Out, crate::ori::api::flowservice::flowpassassertidle::err::Err>;
}