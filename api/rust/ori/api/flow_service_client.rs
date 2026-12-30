use crate::baboon_runtime::BaboonBinDecode;
use crate::baboon_runtime::BaboonBinEncode;
use crate::baboon_runtime::BaboonCodecContext;

pub struct FlowServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    transport_ueba: TU,
    transport_json: TJ,
    ctx: BaboonCodecContext,
}

impl<TU, TJ> FlowServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    pub fn new(transport_ueba: TU, transport_json: TJ, ctx: BaboonCodecContext) -> Self {
        Self { transport_ueba, transport_json, ctx, }
    }

    pub async fn flow_list(&self, arg: crate::ori::api::flowservice::flowlist::input::In) -> Result<crate::ori::api::flowservice::flowlist::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowList", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_list_json(&self, arg: crate::ori::api::flowservice::flowlist::input::In) -> Result<crate::ori::api::flowservice::flowlist::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowList", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowlist::out::Out = <crate::ori::api::flowservice::flowlist::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_status(&self, arg: crate::ori::api::flowservice::flowstatus::input::In) -> Result<crate::ori::api::flowservice::flowstatus::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowStatus", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_status_json(&self, arg: crate::ori::api::flowservice::flowstatus::input::In) -> Result<crate::ori::api::flowservice::flowstatus::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowStatus", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowstatus::out::Out = <crate::ori::api::flowservice::flowstatus::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_start(&self, arg: crate::ori::api::flowservice::flowstart::input::In) -> Result<crate::ori::api::flowservice::flowstart::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowStart", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_start_json(&self, arg: crate::ori::api::flowservice::flowstart::input::In) -> Result<crate::ori::api::flowservice::flowstart::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowStart", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowstart::out::Out = <crate::ori::api::flowservice::flowstart::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_start_pass(&self, arg: crate::ori::api::flowservice::flowstartpass::input::In) -> Result<crate::ori::api::flowservice::flowstartpass::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowStartPass", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_start_pass_json(&self, arg: crate::ori::api::flowservice::flowstartpass::input::In) -> Result<crate::ori::api::flowservice::flowstartpass::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowStartPass", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowstartpass::out::Out = <crate::ori::api::flowservice::flowstartpass::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_pause(&self, arg: crate::ori::api::flowservice::flowpause::input::In) -> Result<crate::ori::api::flowservice::flowpause::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowPause", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_pause_json(&self, arg: crate::ori::api::flowservice::flowpause::input::In) -> Result<crate::ori::api::flowservice::flowpause::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowPause", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowpause::out::Out = <crate::ori::api::flowservice::flowpause::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_await(&self, arg: crate::ori::api::flowservice::flowawait::input::In) -> Result<crate::ori::api::flowservice::flowawait::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowAwait", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_await_json(&self, arg: crate::ori::api::flowservice::flowawait::input::In) -> Result<crate::ori::api::flowservice::flowawait::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowAwait", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowawait::out::Out = <crate::ori::api::flowservice::flowawait::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_resume(&self, arg: crate::ori::api::flowservice::flowresume::input::In) -> Result<crate::ori::api::flowservice::flowresume::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowResume", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_resume_json(&self, arg: crate::ori::api::flowservice::flowresume::input::In) -> Result<crate::ori::api::flowservice::flowresume::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowResume", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowresume::out::Out = <crate::ori::api::flowservice::flowresume::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_close(&self, arg: crate::ori::api::flowservice::flowclose::input::In) -> Result<crate::ori::api::flowservice::flowclose::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowClose", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_close_json(&self, arg: crate::ori::api::flowservice::flowclose::input::In) -> Result<crate::ori::api::flowservice::flowclose::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowClose", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowclose::out::Out = <crate::ori::api::flowservice::flowclose::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_budget_adopt(&self, arg: crate::ori::api::flowservice::flowbudgetadopt::input::In) -> Result<crate::ori::api::flowservice::flowbudgetadopt::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowBudgetAdopt", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_budget_adopt_json(&self, arg: crate::ori::api::flowservice::flowbudgetadopt::input::In) -> Result<crate::ori::api::flowservice::flowbudgetadopt::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowBudgetAdopt", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowbudgetadopt::out::Out = <crate::ori::api::flowservice::flowbudgetadopt::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_pass_reserve(&self, arg: crate::ori::api::flowservice::flowpassreserve::input::In) -> Result<crate::ori::api::flowservice::flowpassreserve::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowPassReserve", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_pass_reserve_json(&self, arg: crate::ori::api::flowservice::flowpassreserve::input::In) -> Result<crate::ori::api::flowservice::flowpassreserve::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowPassReserve", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowpassreserve::out::Out = <crate::ori::api::flowservice::flowpassreserve::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_pass_finish(&self, arg: crate::ori::api::flowservice::flowpassfinish::input::In) -> Result<crate::ori::api::flowservice::flowpassfinish::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowPassFinish", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_pass_finish_json(&self, arg: crate::ori::api::flowservice::flowpassfinish::input::In) -> Result<crate::ori::api::flowservice::flowpassfinish::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowPassFinish", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowpassfinish::out::Out = <crate::ori::api::flowservice::flowpassfinish::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_pass_advance(&self, arg: crate::ori::api::flowservice::flowpassadvance::input::In) -> Result<crate::ori::api::flowservice::flowpassadvance::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowPassAdvance", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_pass_advance_json(&self, arg: crate::ori::api::flowservice::flowpassadvance::input::In) -> Result<crate::ori::api::flowservice::flowpassadvance::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowPassAdvance", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowpassadvance::out::Out = <crate::ori::api::flowservice::flowpassadvance::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn flow_pass_assert_idle(&self, arg: crate::ori::api::flowservice::flowpassassertidle::input::In) -> Result<crate::ori::api::flowservice::flowpassassertidle::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("FlowService", "flowPassAssertIdle", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn flow_pass_assert_idle_json(&self, arg: crate::ori::api::flowservice::flowpassassertidle::input::In) -> Result<crate::ori::api::flowservice::flowpassassertidle::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("FlowService", "flowPassAssertIdle", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::flowservice::flowpassassertidle::out::Out = <crate::ori::api::flowservice::flowpassassertidle::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
}