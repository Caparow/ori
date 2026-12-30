use crate::baboon_runtime::BaboonBinDecode;
use crate::baboon_runtime::BaboonBinEncode;
use crate::baboon_runtime::BaboonCodecContext;

pub struct TaskServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    transport_ueba: TU,
    transport_json: TJ,
    ctx: BaboonCodecContext,
}

impl<TU, TJ> TaskServiceClient<TU, TJ>
where
TU: Fn(&str, &str, &[u8]) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
    TJ: Fn(&str, &str, &str) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>> + Send>> + Send + Sync,
{
    pub fn new(transport_ueba: TU, transport_json: TJ, ctx: BaboonCodecContext) -> Self {
        Self { transport_ueba, transport_json, ctx, }
    }

    pub async fn task_add(&self, arg: crate::ori::api::taskservice::taskadd::input::In) -> Result<crate::ori::api::taskservice::taskadd::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskAdd", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_add_json(&self, arg: crate::ori::api::taskservice::taskadd::input::In) -> Result<crate::ori::api::taskservice::taskadd::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskAdd", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskadd::out::Out = <crate::ori::api::taskservice::taskadd::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_show(&self, arg: crate::ori::api::taskservice::taskshow::input::In) -> Result<crate::ori::api::taskservice::taskshow::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskShow", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_show_json(&self, arg: crate::ori::api::taskservice::taskshow::input::In) -> Result<crate::ori::api::taskservice::taskshow::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskShow", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskshow::out::Out = <crate::ori::api::taskservice::taskshow::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_context(&self, arg: crate::ori::api::taskservice::taskcontext::input::In) -> Result<crate::ori::api::taskservice::taskcontext::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskContext", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_context_json(&self, arg: crate::ori::api::taskservice::taskcontext::input::In) -> Result<crate::ori::api::taskservice::taskcontext::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskContext", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskcontext::out::Out = <crate::ori::api::taskservice::taskcontext::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_list(&self, arg: crate::ori::api::taskservice::tasklist::input::In) -> Result<crate::ori::api::taskservice::tasklist::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskList", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_list_json(&self, arg: crate::ori::api::taskservice::tasklist::input::In) -> Result<crate::ori::api::taskservice::tasklist::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskList", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::tasklist::out::Out = <crate::ori::api::taskservice::tasklist::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_projects(&self, arg: crate::ori::api::taskservice::taskprojects::input::In) -> Result<crate::ori::api::taskservice::taskprojects::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskProjects", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_projects_json(&self, arg: crate::ori::api::taskservice::taskprojects::input::In) -> Result<crate::ori::api::taskservice::taskprojects::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskProjects", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskprojects::out::Out = <crate::ori::api::taskservice::taskprojects::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_tags(&self, arg: crate::ori::api::taskservice::tasktags::input::In) -> Result<crate::ori::api::taskservice::tasktags::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskTags", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_tags_json(&self, arg: crate::ori::api::taskservice::tasktags::input::In) -> Result<crate::ori::api::taskservice::tasktags::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskTags", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::tasktags::out::Out = <crate::ori::api::taskservice::tasktags::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_update(&self, arg: crate::ori::api::taskservice::taskupdate::input::In) -> Result<crate::ori::api::taskservice::taskupdate::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskUpdate", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_update_json(&self, arg: crate::ori::api::taskservice::taskupdate::input::In) -> Result<crate::ori::api::taskservice::taskupdate::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskUpdate", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskupdate::out::Out = <crate::ori::api::taskservice::taskupdate::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_update_bulk(&self, arg: crate::ori::api::taskservice::taskupdatebulk::input::In) -> Result<crate::ori::api::taskservice::taskupdatebulk::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskUpdateBulk", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_update_bulk_json(&self, arg: crate::ori::api::taskservice::taskupdatebulk::input::In) -> Result<crate::ori::api::taskservice::taskupdatebulk::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskUpdateBulk", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskupdatebulk::out::Out = <crate::ori::api::taskservice::taskupdatebulk::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_delete(&self, arg: crate::ori::api::taskservice::taskdelete::input::In) -> Result<crate::ori::api::taskservice::taskdelete::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskDelete", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_delete_json(&self, arg: crate::ori::api::taskservice::taskdelete::input::In) -> Result<crate::ori::api::taskservice::taskdelete::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskDelete", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskdelete::out::Out = <crate::ori::api::taskservice::taskdelete::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_note(&self, arg: crate::ori::api::taskservice::tasknote::input::In) -> Result<crate::ori::api::taskservice::tasknote::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskNote", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_note_json(&self, arg: crate::ori::api::taskservice::tasknote::input::In) -> Result<crate::ori::api::taskservice::tasknote::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskNote", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::tasknote::out::Out = <crate::ori::api::taskservice::tasknote::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_log(&self, arg: crate::ori::api::taskservice::tasklog::input::In) -> Result<crate::ori::api::taskservice::tasklog::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskLog", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_log_json(&self, arg: crate::ori::api::taskservice::tasklog::input::In) -> Result<crate::ori::api::taskservice::tasklog::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskLog", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::tasklog::out::Out = <crate::ori::api::taskservice::tasklog::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_history(&self, arg: crate::ori::api::taskservice::taskhistory::input::In) -> Result<crate::ori::api::taskservice::taskhistory::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskHistory", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_history_json(&self, arg: crate::ori::api::taskservice::taskhistory::input::In) -> Result<crate::ori::api::taskservice::taskhistory::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskHistory", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskhistory::out::Out = <crate::ori::api::taskservice::taskhistory::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_move(&self, arg: crate::ori::api::taskservice::taskmove::input::In) -> Result<crate::ori::api::taskservice::taskmove::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskMove", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_move_json(&self, arg: crate::ori::api::taskservice::taskmove::input::In) -> Result<crate::ori::api::taskservice::taskmove::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskMove", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskmove::out::Out = <crate::ori::api::taskservice::taskmove::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_archive(&self, arg: crate::ori::api::taskservice::taskarchive::input::In) -> Result<crate::ori::api::taskservice::taskarchive::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskArchive", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_archive_json(&self, arg: crate::ori::api::taskservice::taskarchive::input::In) -> Result<crate::ori::api::taskservice::taskarchive::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskArchive", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskarchive::out::Out = <crate::ori::api::taskservice::taskarchive::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_reopen(&self, arg: crate::ori::api::taskservice::taskreopen::input::In) -> Result<crate::ori::api::taskservice::taskreopen::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskReopen", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_reopen_json(&self, arg: crate::ori::api::taskservice::taskreopen::input::In) -> Result<crate::ori::api::taskservice::taskreopen::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskReopen", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskreopen::out::Out = <crate::ori::api::taskservice::taskreopen::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_link(&self, arg: crate::ori::api::taskservice::tasklink::input::In) -> Result<crate::ori::api::taskservice::tasklink::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskLink", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_link_json(&self, arg: crate::ori::api::taskservice::tasklink::input::In) -> Result<crate::ori::api::taskservice::tasklink::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskLink", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::tasklink::out::Out = <crate::ori::api::taskservice::tasklink::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_unlink(&self, arg: crate::ori::api::taskservice::taskunlink::input::In) -> Result<crate::ori::api::taskservice::taskunlink::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskUnlink", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_unlink_json(&self, arg: crate::ori::api::taskservice::taskunlink::input::In) -> Result<crate::ori::api::taskservice::taskunlink::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskUnlink", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskunlink::out::Out = <crate::ori::api::taskservice::taskunlink::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_links(&self, arg: crate::ori::api::taskservice::tasklinks::input::In) -> Result<crate::ori::api::taskservice::tasklinks::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskLinks", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_links_json(&self, arg: crate::ori::api::taskservice::tasklinks::input::In) -> Result<crate::ori::api::taskservice::tasklinks::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskLinks", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::tasklinks::out::Out = <crate::ori::api::taskservice::tasklinks::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
    
    pub async fn task_read(&self, arg: crate::ori::api::taskservice::taskread::input::In) -> Result<crate::ori::api::taskservice::taskread::out::Out, Box<dyn std::error::Error>> {
        let mut buf = Vec::new();
        BaboonBinEncode::encode_ueba(&arg, &self.ctx, &mut buf)?;
        let resp = (self.transport_ueba)("TaskService", "taskRead", &buf).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let mut cursor = std::io::Cursor::new(resp);
        Ok(BaboonBinDecode::decode_ueba(&self.ctx, &mut cursor)?)
    }
    
    pub async fn task_read_json(&self, arg: crate::ori::api::taskservice::taskread::input::In) -> Result<crate::ori::api::taskservice::taskread::out::Out, Box<dyn std::error::Error>> {
        let encoded = arg.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact)?.to_string();
        let resp = (self.transport_json)("TaskService", "taskRead", &encoded).await.map_err(|e| -> Box<dyn std::error::Error> { e })?;
        let parsed: serde_json::Value = serde_json::from_str(&resp)?;
        let decoded: crate::ori::api::taskservice::taskread::out::Out = <crate::ori::api::taskservice::taskread::out::Out>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed)?;
        Ok(decoded)
    }
}