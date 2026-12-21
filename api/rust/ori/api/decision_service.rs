

pub trait DecisionService {
    async fn task_decisions(&self, arg: crate::ori::api::decisionservice::taskdecisions::input::In) -> Result<crate::ori::api::decisionservice::taskdecisions::out::Out, crate::ori::api::decisionservice::taskdecisions::err::Err>;
    async fn task_answer(&self, arg: crate::ori::api::decisionservice::taskanswer::input::In) -> Result<crate::ori::api::decisionservice::taskanswer::out::Out, crate::ori::api::decisionservice::taskanswer::err::Err>;
}