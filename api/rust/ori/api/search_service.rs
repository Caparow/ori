

pub trait SearchService {
    async fn search_query(&self, arg: crate::ori::api::searchservice::searchquery::input::In) -> Result<crate::ori::api::searchservice::searchquery::out::Out, crate::ori::api::searchservice::searchquery::err::Err>;
    async fn search_read(&self, arg: crate::ori::api::searchservice::searchread::input::In) -> Result<crate::ori::api::searchservice::searchread::out::Out, crate::ori::api::searchservice::searchread::err::Err>;
}