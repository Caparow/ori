

pub trait ActivityService {
    async fn recap(&self, arg: crate::ori::api::activityservice::recap::input::In) -> Result<crate::ori::api::activityservice::recap::out::Out, crate::ori::api::activityservice::recap::err::Err>;
    async fn timeline(&self, arg: crate::ori::api::activityservice::timeline::input::In) -> Result<crate::ori::api::activityservice::timeline::out::Out, crate::ori::api::activityservice::timeline::err::Err>;
}