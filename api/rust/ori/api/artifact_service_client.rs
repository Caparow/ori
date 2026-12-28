use crate::baboon_runtime::BaboonBinDecode;
use crate::baboon_runtime::BaboonBinEncode;
use crate::baboon_runtime::BaboonCodecContext;

pub struct ArtifactServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    transport_ueba: TU,
    transport_json: TJ,
    ctx: BaboonCodecContext,
}

impl<TU, TJ> ArtifactServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    pub fn new(transport_ueba: TU, transport_json: TJ, ctx: BaboonCodecContext) -> Self {
        Self { transport_ueba, transport_json, ctx, }
    }

    pub async fn artifact_add(&self, arg: crate::ori::api::artifactservice::artifactadd::input::In) -> Result<crate::ori::api::artifactservice::artifactadd::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactAdd", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_add_json(&self, arg: crate::ori::api::artifactservice::artifactadd::input::In) -> Result<crate::ori::api::artifactservice::artifactadd::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactAdd", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactadd::out::Out = <crate::ori::api::artifactservice::artifactadd::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_upload_begin(&self, arg: crate::ori::api::artifactservice::artifactuploadbegin::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadbegin::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactUploadBegin", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_upload_begin_json(&self, arg: crate::ori::api::artifactservice::artifactuploadbegin::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadbegin::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactUploadBegin", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactuploadbegin::out::Out = <crate::ori::api::artifactservice::artifactuploadbegin::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_upload_chunk(&self, arg: crate::ori::api::artifactservice::artifactuploadchunk::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadchunk::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactUploadChunk", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_upload_chunk_json(&self, arg: crate::ori::api::artifactservice::artifactuploadchunk::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadchunk::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactUploadChunk", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactuploadchunk::out::Out = <crate::ori::api::artifactservice::artifactuploadchunk::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_upload_status(&self, arg: crate::ori::api::artifactservice::artifactuploadstatus::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadstatus::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactUploadStatus", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_upload_status_json(&self, arg: crate::ori::api::artifactservice::artifactuploadstatus::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadstatus::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactUploadStatus", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactuploadstatus::out::Out = <crate::ori::api::artifactservice::artifactuploadstatus::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_upload_finish(&self, arg: crate::ori::api::artifactservice::artifactuploadfinish::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadfinish::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactUploadFinish", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_upload_finish_json(&self, arg: crate::ori::api::artifactservice::artifactuploadfinish::input::In) -> Result<crate::ori::api::artifactservice::artifactuploadfinish::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactUploadFinish", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactuploadfinish::out::Out = <crate::ori::api::artifactservice::artifactuploadfinish::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_link(&self, arg: crate::ori::api::artifactservice::artifactlink::input::In) -> Result<crate::ori::api::artifactservice::artifactlink::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactLink", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_link_json(&self, arg: crate::ori::api::artifactservice::artifactlink::input::In) -> Result<crate::ori::api::artifactservice::artifactlink::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactLink", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactlink::out::Out = <crate::ori::api::artifactservice::artifactlink::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_update(&self, arg: crate::ori::api::artifactservice::artifactupdate::input::In) -> Result<crate::ori::api::artifactservice::artifactupdate::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactUpdate", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_update_json(&self, arg: crate::ori::api::artifactservice::artifactupdate::input::In) -> Result<crate::ori::api::artifactservice::artifactupdate::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactUpdate", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactupdate::out::Out = <crate::ori::api::artifactservice::artifactupdate::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_list(&self, arg: crate::ori::api::artifactservice::artifactlist::input::In) -> Result<crate::ori::api::artifactservice::artifactlist::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactList", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_list_json(&self, arg: crate::ori::api::artifactservice::artifactlist::input::In) -> Result<crate::ori::api::artifactservice::artifactlist::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactList", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactlist::out::Out = <crate::ori::api::artifactservice::artifactlist::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_show(&self, arg: crate::ori::api::artifactservice::artifactshow::input::In) -> Result<crate::ori::api::artifactservice::artifactshow::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactShow", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_show_json(&self, arg: crate::ori::api::artifactservice::artifactshow::input::In) -> Result<crate::ori::api::artifactservice::artifactshow::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactShow", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactshow::out::Out = <crate::ori::api::artifactservice::artifactshow::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_read(&self, arg: crate::ori::api::artifactservice::artifactread::input::In) -> Result<crate::ori::api::artifactservice::artifactread::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactRead", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_read_json(&self, arg: crate::ori::api::artifactservice::artifactread::input::In) -> Result<crate::ori::api::artifactservice::artifactread::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactRead", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactread::out::Out = <crate::ori::api::artifactservice::artifactread::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_delete(&self, arg: crate::ori::api::artifactservice::artifactdelete::input::In) -> Result<crate::ori::api::artifactservice::artifactdelete::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactDelete", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_delete_json(&self, arg: crate::ori::api::artifactservice::artifactdelete::input::In) -> Result<crate::ori::api::artifactservice::artifactdelete::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactDelete", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactdelete::out::Out = <crate::ori::api::artifactservice::artifactdelete::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn artifact_remove(&self, arg: crate::ori::api::artifactservice::artifactremove::input::In) -> Result<crate::ori::api::artifactservice::artifactremove::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("ArtifactService", "artifactRemove", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn artifact_remove_json(&self, arg: crate::ori::api::artifactservice::artifactremove::input::In) -> Result<crate::ori::api::artifactservice::artifactremove::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("ArtifactService", "artifactRemove", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::artifactservice::artifactremove::out::Out = <crate::ori::api::artifactservice::artifactremove::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
}