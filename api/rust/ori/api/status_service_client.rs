use crate::baboon_runtime::BaboonBinDecode;
use crate::baboon_runtime::BaboonBinEncode;
use crate::baboon_runtime::BaboonCodecContext;

pub struct StatusServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    transport_ueba: TU,
    transport_json: TJ,
    ctx: BaboonCodecContext,
}

impl<TU, TJ> StatusServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    pub fn new(transport_ueba: TU, transport_json: TJ, ctx: BaboonCodecContext) -> Self {
        Self { transport_ueba, transport_json, ctx, }
    }

    pub async fn get_version_info(&self, arg: crate::ori::api::statusservice::getversioninfo::input::In) -> Result<crate::ori::api::statusservice::getversioninfo::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("StatusService", "getVersionInfo", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn get_version_info_json(&self, arg: crate::ori::api::statusservice::getversioninfo::input::In) -> Result<crate::ori::api::statusservice::getversioninfo::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("StatusService", "getVersionInfo", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::statusservice::getversioninfo::out::Out = <crate::ori::api::statusservice::getversioninfo::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn settings(&self, arg: crate::ori::api::statusservice::settings::input::In) -> Result<crate::ori::api::statusservice::settings::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("StatusService", "settings", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn settings_json(&self, arg: crate::ori::api::statusservice::settings::input::In) -> Result<crate::ori::api::statusservice::settings::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("StatusService", "settings", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::statusservice::settings::out::Out = <crate::ori::api::statusservice::settings::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn streams(&self, arg: crate::ori::api::statusservice::streams::input::In) -> Result<crate::ori::api::statusservice::streams::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("StatusService", "streams", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn streams_json(&self, arg: crate::ori::api::statusservice::streams::input::In) -> Result<crate::ori::api::statusservice::streams::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("StatusService", "streams", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::statusservice::streams::out::Out = <crate::ori::api::statusservice::streams::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
}