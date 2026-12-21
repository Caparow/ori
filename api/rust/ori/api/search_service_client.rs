use crate::baboon_runtime::BaboonBinDecode;
use crate::baboon_runtime::BaboonBinEncode;
use crate::baboon_runtime::BaboonCodecContext;

pub struct SearchServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    transport_ueba: TU,
    transport_json: TJ,
    ctx: BaboonCodecContext,
}

impl<TU, TJ> SearchServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    pub fn new(transport_ueba: TU, transport_json: TJ, ctx: BaboonCodecContext) -> Self {
        Self { transport_ueba, transport_json, ctx, }
    }

    pub async fn search_query(&self, arg: crate::ori::api::searchservice::searchquery::input::In) -> Result<crate::ori::api::searchservice::searchquery::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("SearchService", "searchQuery", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn search_query_json(&self, arg: crate::ori::api::searchservice::searchquery::input::In) -> Result<crate::ori::api::searchservice::searchquery::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("SearchService", "searchQuery", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::searchservice::searchquery::out::Out = <crate::ori::api::searchservice::searchquery::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn search_read(&self, arg: crate::ori::api::searchservice::searchread::input::In) -> Result<crate::ori::api::searchservice::searchread::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("SearchService", "searchRead", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn search_read_json(&self, arg: crate::ori::api::searchservice::searchread::input::In) -> Result<crate::ori::api::searchservice::searchread::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("SearchService", "searchRead", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::searchservice::searchread::out::Out = <crate::ori::api::searchservice::searchread::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
}