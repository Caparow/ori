

pub trait ArtifactService {
    async fn artifact_add(&self, arg: crate::ori::api::artifactservice::artifactadd::input::In) -> Result<crate::ori::api::artifactservice::artifactadd::out::Out, crate::ori::api::artifactservice::artifactadd::err::Err>;
    async fn artifact_upload_begin(&self, arg: crate::ori::api::artifactservice::artifactuploadbegin::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadbegin::out::Out, crate::ori::api::artifactservice::artifactuploadbegin::err::Err>;
    async fn artifact_upload_chunk(&self, arg: crate::ori::api::artifactservice::artifactuploadchunk::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadchunk::out::Out, crate::ori::api::artifactservice::artifactuploadchunk::err::Err>;
    async fn artifact_upload_status(&self, arg: crate::ori::api::artifactservice::artifactuploadstatus::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadstatus::out::Out, crate::ori::api::artifactservice::artifactuploadstatus::err::Err>;
    async fn artifact_upload_finish(&self, arg: crate::ori::api::artifactservice::artifactuploadfinish::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadfinish::out::Out, crate::ori::api::artifactservice::artifactuploadfinish::err::Err>;
    async fn artifact_link(&self, arg: crate::ori::api::artifactservice::artifactlink::input::In) -> Result<crate::ori::api::artifactservice::artifactlink::out::Out, crate::ori::api::artifactservice::artifactlink::err::Err>;
    async fn artifact_update(&self, arg: crate::ori::api::artifactservice::artifactupdate::input::In) -> Result<crate::ori::api::artifactservice::artifactupdate::out::Out, crate::ori::api::artifactservice::artifactupdate::err::Err>;
    async fn artifact_list(&self, arg: crate::ori::api::artifactservice::artifactlist::input::In) -> Result<crate::ori::api::artifactservice::artifactlist::out::Out, crate::ori::api::artifactservice::artifactlist::err::Err>;
    async fn artifact_show(&self, arg: crate::ori::api::artifactservice::artifactshow::input::In) -> Result<crate::ori::api::artifactservice::artifactshow::out::Out, crate::ori::api::artifactservice::artifactshow::err::Err>;
    async fn artifact_read(&self, arg: crate::ori::api::artifactservice::artifactread::input::In) -> Result<crate::ori::api::artifactservice::artifactread::out::Out, crate::ori::api::artifactservice::artifactread::err::Err>;
    async fn artifact_delete(&self, arg: crate::ori::api::artifactservice::artifactdelete::input::In) -> Result<crate::ori::api::artifactservice::artifactdelete::out::Out, crate::ori::api::artifactservice::artifactdelete::err::Err>;
    async fn artifact_remove(&self, arg: crate::ori::api::artifactservice::artifactremove::input::In) -> Result<crate::ori::api::artifactservice::artifactremove::out::Out, crate::ori::api::artifactservice::artifactremove::err::Err>;
}