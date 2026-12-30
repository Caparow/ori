use crate::baboon_codecs_facade::{
    AbstractBaboonJsonCodecsImpl, AbstractBaboonUebaCodecsImpl,
    BaboonAnyBinCodec, BaboonAnyJsonCodec, BaboonAnyMeta,
    BaboonCodecsFacade, BaboonDomainVersion, BaboonGeneratedDyn,
};
use crate::baboon_runtime::{BaboonBinDecode, BaboonBinEncode, BaboonCodecContext};
use std::io::{Read, Write};
use std::sync::Arc;

impl BaboonGeneratedDyn for crate::ori::api::searchservice::searchquery::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/SearchService/searchQuery#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct SearchServiceSearchQueryInV1_0_0BinCodec;
impl BaboonAnyBinCodec for SearchServiceSearchQueryInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchQuery#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchquery::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchQueryInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchquery::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct SearchServiceSearchQueryInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for SearchServiceSearchQueryInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchQuery#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchquery::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchQueryInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchquery::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskprojects::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskProjects#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskProjectsInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskProjectsInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskProjects#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskprojects::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskProjectsInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskprojects::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskProjectsInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskProjectsInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskProjects#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskprojects::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskProjectsInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskprojects::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectremove::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectRemove#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectRemoveInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectRemoveInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectRemove#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectremove::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectRemoveInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectremove::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectRemoveInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectRemoveInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectRemove#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectremove::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectRemoveInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectremove::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskadd::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskAdd#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskAddOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskAddOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskAdd#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskadd::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskAddOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskadd::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskAddOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskAddOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskAdd#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskadd::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskAddOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskadd::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_detail::TaskDetail {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskDetail" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskDetailV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskDetailV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskDetail" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_detail::TaskDetail>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskDetailV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_detail::TaskDetail as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskDetailV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskDetailV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskDetail" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_detail::TaskDetail>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskDetailV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_detail::TaskDetail>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::streams::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/streams#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceStreamsOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceStreamsOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/streams#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::streams::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceStreamsOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::streams::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceStreamsOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceStreamsOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/streams#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::streams::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceStreamsOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::streams::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskdelete::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskDelete#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskDeleteErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskDeleteErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskDelete#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskdelete::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskDeleteErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskdelete::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskDeleteErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskDeleteErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskDelete#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskdelete::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskDeleteErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskdelete::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowbudgetadopt::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowBudgetAdoptInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowBudgetAdoptInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowbudgetadopt::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowBudgetAdoptInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowbudgetadopt::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowBudgetAdoptInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowBudgetAdoptInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowbudgetadopt::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowBudgetAdoptInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowbudgetadopt::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowresume::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowResume#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowResumeOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowResumeOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowResume#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowresume::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowResumeOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowresume::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowResumeOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowResumeOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowResume#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowresume::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowResumeOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowresume::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasknote::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskNote#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskNoteOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskNoteOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskNote#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasknote::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskNoteOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasknote::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskNoteOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskNoteOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskNote#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasknote::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskNoteOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasknote::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::coverage::Coverage {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Coverage" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct CoverageV1_0_0BinCodec;
impl BaboonAnyBinCodec for CoverageV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Coverage" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::coverage::Coverage>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("CoverageV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::coverage::Coverage as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct CoverageV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for CoverageV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Coverage" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::coverage::Coverage>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("CoverageV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::coverage::Coverage>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassassertidle::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassAssertIdleErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassAssertIdleErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassassertidle::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAssertIdleErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassassertidle::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassAssertIdleErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassAssertIdleErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassassertidle::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAssertIdleErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassassertidle::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklist::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskList#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskListOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskListOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskList#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklist::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskListOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklist::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskListOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskListOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskList#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklist::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskListOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklist::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::searchservice::searchread::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/SearchService/searchRead#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct SearchServiceSearchReadOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for SearchServiceSearchReadOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchRead#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchread::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchReadOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchread::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct SearchServiceSearchReadOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for SearchServiceSearchReadOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchRead#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchread::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchReadOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchread::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstartpass::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStartPass#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStartPassOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStartPassOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStartPass#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstartpass::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartPassOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstartpass::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStartPassOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStartPassOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStartPass#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstartpass::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartPassOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstartpass::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactadd::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactAdd#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactAddErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactAddErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactAdd#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactadd::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactAddErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactadd::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactAddErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactAddErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactAdd#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactadd::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactAddErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactadd::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flow::Flow {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Flow" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Flow" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flow::Flow>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flow::Flow as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Flow" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flow::Flow>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flow::Flow>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadstatus::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadStatusOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadStatusOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadstatus::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadStatusOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadstatus::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadStatusOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadStatusOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadstatus::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadStatusOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadstatus::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpause::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPause#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPauseErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPauseErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPause#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpause::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPauseErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpause::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPauseErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPauseErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPause#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpause::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPauseErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpause::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactread::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactRead#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactReadInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactReadInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRead#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactread::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactReadInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactread::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactReadInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactReadInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRead#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactread::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactReadInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactread::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklist::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskList#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskListInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskListInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskList#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklist::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskListInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklist::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskListInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskListInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskList#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklist::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskListInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklist::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklink::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLink#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLinkErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLinkErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLink#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklink::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinkErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklink::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLinkErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLinkErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLink#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklink::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinkErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklink::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectadd::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectAdd#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectAddOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectAddOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectAdd#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectadd::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectAddOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectadd::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectAddOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectAddOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectAdd#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectadd::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectAddOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectadd::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::database_header::DatabaseHeader {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#DatabaseHeader" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DatabaseHeaderV1_0_0BinCodec;
impl BaboonAnyBinCodec for DatabaseHeaderV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#DatabaseHeader" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::database_header::DatabaseHeader>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DatabaseHeaderV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::database_header::DatabaseHeader as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DatabaseHeaderV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DatabaseHeaderV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#DatabaseHeader" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::database_header::DatabaseHeader>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DatabaseHeaderV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::database_header::DatabaseHeader>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactremove::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactRemove#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactRemoveInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactRemoveInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRemove#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactremove::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactRemoveInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactremove::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactRemoveInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactRemoveInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRemove#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactremove::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactRemoveInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactremove::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskupdate::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUpdate#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUpdateInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUpdateInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdate#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdate::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdate::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUpdateInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUpdateInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdate#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdate::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdate::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskarchive::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskArchive#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskArchiveInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskArchiveInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskArchive#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskarchive::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskArchiveInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskarchive::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskArchiveInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskArchiveInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskArchive#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskarchive::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskArchiveInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskarchive::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassfinish::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassFinish#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassFinishInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassFinishInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassFinish#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassfinish::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassFinishInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassfinish::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassFinishInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassFinishInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassFinish#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassfinish::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassFinishInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassfinish::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::review_gate::ReviewGate {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ReviewGate" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ReviewGateV1_0_0BinCodec;
impl BaboonAnyBinCodec for ReviewGateV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ReviewGate" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::review_gate::ReviewGate>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ReviewGateV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::review_gate::ReviewGate as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ReviewGateV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ReviewGateV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ReviewGate" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::review_gate::ReviewGate>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ReviewGateV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::review_gate::ReviewGate>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskshow::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskShow#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskShowInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskShowInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskShow#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskshow::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskShowInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskshow::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskShowInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskShowInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskShow#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskshow::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskShowInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskshow::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::searchservice::searchread::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/SearchService/searchRead#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct SearchServiceSearchReadErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for SearchServiceSearchReadErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchRead#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchread::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchReadErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchread::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct SearchServiceSearchReadErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for SearchServiceSearchReadErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchRead#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchread::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchReadErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchread::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::decisionservice::taskdecisions::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/DecisionService/taskDecisions#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DecisionServiceTaskDecisionsOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for DecisionServiceTaskDecisionsOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskDecisions#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskdecisions::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskDecisionsOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskdecisions::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DecisionServiceTaskDecisionsOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DecisionServiceTaskDecisionsOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskDecisions#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskdecisions::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskDecisionsOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskdecisions::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskupdatebulk::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUpdateBulkOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUpdateBulkOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdatebulk::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateBulkOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdatebulk::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUpdateBulkOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUpdateBulkOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdatebulk::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateBulkOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdatebulk::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadbegin::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadBeginOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadBeginOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadbegin::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadBeginOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadbegin::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadBeginOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadBeginOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadbegin::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadBeginOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadbegin::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskunlink::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUnlink#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUnlinkOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUnlinkOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUnlink#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskunlink::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUnlinkOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskunlink::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUnlinkOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUnlinkOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUnlink#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskunlink::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUnlinkOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskunlink::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::searchservice::searchquery::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/SearchService/searchQuery#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct SearchServiceSearchQueryErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for SearchServiceSearchQueryErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchQuery#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchquery::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchQueryErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchquery::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct SearchServiceSearchQueryErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for SearchServiceSearchQueryErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchQuery#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchquery::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchQueryErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchquery::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskcontext::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskContext#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskContextInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskContextInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskContext#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskcontext::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskContextInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskcontext::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskContextInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskContextInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskContext#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskcontext::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskContextInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskcontext::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassreserve::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassReserve#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassReserveErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassReserveErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassReserve#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassreserve::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassReserveErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassreserve::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassReserveErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassReserveErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassReserve#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassreserve::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassReserveErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassreserve::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskcontext::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskContext#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskContextOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskContextOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskContext#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskcontext::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskContextOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskcontext::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskContextOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskContextOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskContext#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskcontext::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskContextOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskcontext::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowawait::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowAwait#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowAwaitOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowAwaitOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowAwait#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowawait::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowAwaitOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowawait::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowAwaitOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowAwaitOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowAwait#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowawait::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowAwaitOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowawait::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassfinish::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassFinish#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassFinishOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassFinishOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassFinish#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassfinish::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassFinishOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassfinish::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassFinishOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassFinishOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassFinish#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassfinish::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassFinishOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassfinish::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklink::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLink#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLinkOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLinkOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLink#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklink::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinkOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklink::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLinkOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLinkOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLink#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklink::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinkOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklink::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadchunk::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadChunkOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadChunkOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadchunk::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadChunkOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadchunk::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadChunkOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadChunkOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadchunk::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadChunkOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadchunk::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpause::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPause#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPauseInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPauseInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPause#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpause::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPauseInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpause::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPauseInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPauseInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPause#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpause::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPauseInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpause::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskarchive::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskArchive#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskArchiveOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskArchiveOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskArchive#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskarchive::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskArchiveOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskarchive::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskArchiveOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskArchiveOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskArchive#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskarchive::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskArchiveOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskarchive::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::activityservice::timeline::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ActivityService/timeline#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ActivityServiceTimelineErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ActivityServiceTimelineErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/timeline#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::timeline::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceTimelineErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::timeline::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ActivityServiceTimelineErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ActivityServiceTimelineErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/timeline#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::timeline::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceTimelineErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::timeline::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactadd::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactAdd#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactAddInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactAddInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactAdd#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactadd::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactAddInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactadd::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactAddInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactAddInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactAdd#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactadd::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactAddInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactadd::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::context_blocker::ContextBlocker {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ContextBlocker" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ContextBlockerV1_0_0BinCodec;
impl BaboonAnyBinCodec for ContextBlockerV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextBlocker" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_blocker::ContextBlocker>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextBlockerV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_blocker::ContextBlocker as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ContextBlockerV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ContextBlockerV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextBlocker" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_blocker::ContextBlocker>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextBlockerV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_blocker::ContextBlocker>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowbudgetadopt::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowBudgetAdoptOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowBudgetAdoptOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowbudgetadopt::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowBudgetAdoptOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowbudgetadopt::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowBudgetAdoptOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowBudgetAdoptOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowbudgetadopt::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowBudgetAdoptOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowbudgetadopt::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskhistory::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskHistory#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskHistoryErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskHistoryErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskHistory#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskhistory::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskHistoryErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskhistory::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskHistoryErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskHistoryErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskHistory#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskhistory::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskHistoryErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskhistory::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactshow::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactShow#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactShowErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactShowErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactShow#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactshow::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactShowErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactshow::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactShowErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactShowErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactShow#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactshow::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactShowErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactshow::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskupdate::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUpdate#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUpdateOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUpdateOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdate#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdate::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdate::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUpdateOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUpdateOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdate#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdate::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdate::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskread::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskRead#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskReadInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskReadInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskRead#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskread::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReadInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskread::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskReadInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskReadInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskRead#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskread::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReadInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskread::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassreserve::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassReserve#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassReserveInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassReserveInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassReserve#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassreserve::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassReserveInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassreserve::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassReserveInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassReserveInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassReserve#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassreserve::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassReserveInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassreserve::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_target::TaskTarget {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskTarget" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskTargetV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskTargetV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskTarget" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_target::TaskTarget>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskTargetV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_target::TaskTarget as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskTargetV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskTargetV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskTarget" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_target::TaskTarget>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskTargetV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_target::TaskTarget>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::settings::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/settings#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceSettingsOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceSettingsOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/settings#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::settings::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceSettingsOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::settings::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceSettingsOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceSettingsOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/settings#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::settings::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceSettingsOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::settings::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasktags::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskTags#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskTagsOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskTagsOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskTags#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasktags::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskTagsOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasktags::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskTagsOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskTagsOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskTags#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasktags::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskTagsOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasktags::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifact_update::ArtifactUpdate {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ArtifactUpdate" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactUpdateV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactUpdateV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArtifactUpdate" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact_update::ArtifactUpdate>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactUpdateV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact_update::ArtifactUpdate as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactUpdateV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactUpdateV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArtifactUpdate" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact_update::ArtifactUpdate>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactUpdateV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact_update::ArtifactUpdate>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::getversioninfo::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/getVersionInfo#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceGetVersionInfoErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceGetVersionInfoErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/getVersionInfo#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::getversioninfo::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceGetVersionInfoErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::getversioninfo::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceGetVersionInfoErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceGetVersionInfoErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/getVersionInfo#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::getversioninfo::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceGetVersionInfoErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::getversioninfo::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowawait::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowAwait#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowAwaitInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowAwaitInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowAwait#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowawait::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowAwaitInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowawait::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowAwaitInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowAwaitInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowAwait#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowawait::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowAwaitInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowawait::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::decisionservice::taskanswer::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/DecisionService/taskAnswer#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DecisionServiceTaskAnswerInV1_0_0BinCodec;
impl BaboonAnyBinCodec for DecisionServiceTaskAnswerInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskAnswer#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskanswer::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskAnswerInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskanswer::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DecisionServiceTaskAnswerInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DecisionServiceTaskAnswerInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskAnswer#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskanswer::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskAnswerInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskanswer::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifact_target::ArtifactTarget {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ArtifactTarget" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactTargetV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactTargetV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArtifactTarget" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact_target::ArtifactTarget>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactTargetV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact_target::ArtifactTarget as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactTargetV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactTargetV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArtifactTarget" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact_target::ArtifactTarget>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactTargetV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact_target::ArtifactTarget>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstatus::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStatus#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStatusOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStatusOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStatus#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstatus::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStatusOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstatus::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStatusOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStatusOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStatus#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstatus::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStatusOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstatus::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowbudgetadopt::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowBudgetAdoptErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowBudgetAdoptErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowbudgetadopt::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowBudgetAdoptErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowbudgetadopt::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowBudgetAdoptErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowBudgetAdoptErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowBudgetAdopt#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowbudgetadopt::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowBudgetAdoptErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowbudgetadopt::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskdelete::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskDelete#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskDeleteInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskDeleteInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskDelete#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskdelete::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskDeleteInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskdelete::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskDeleteInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskDeleteInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskDelete#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskdelete::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskDeleteInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskdelete::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactlist::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactList#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactListErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactListErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactList#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlist::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactListErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlist::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactListErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactListErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactList#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlist::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactListErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlist::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::context_task::ContextTask {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ContextTask" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ContextTaskV1_0_0BinCodec;
impl BaboonAnyBinCodec for ContextTaskV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextTask" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_task::ContextTask>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextTaskV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_task::ContextTask as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ContextTaskV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ContextTaskV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextTask" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_task::ContextTask>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextTaskV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_task::ContextTask>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadchunk::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadChunkInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadChunkInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadchunk::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadChunkInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadchunk::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadChunkInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadChunkInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadchunk::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadChunkInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadchunk::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadfinish::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadFinishErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadFinishErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadfinish::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadFinishErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadfinish::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadFinishErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadFinishErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadfinish::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadFinishErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadfinish::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::getversioninfo::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/getVersionInfo#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceGetVersionInfoOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceGetVersionInfoOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/getVersionInfo#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::getversioninfo::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceGetVersionInfoOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::getversioninfo::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceGetVersionInfoOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceGetVersionInfoOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/getVersionInfo#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::getversioninfo::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceGetVersionInfoOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::getversioninfo::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassfinish::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassFinish#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassFinishErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassFinishErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassFinish#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassfinish::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassFinishErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassfinish::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassFinishErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassFinishErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassFinish#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassfinish::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassFinishErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassfinish::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskmove::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskMove#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskMoveOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskMoveOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskMove#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskmove::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskMoveOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskmove::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskMoveOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskMoveOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskMove#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskmove::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskMoveOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskmove::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::dashboard_counts::DashboardCounts {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#DashboardCounts" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DashboardCountsV1_0_0BinCodec;
impl BaboonAnyBinCodec for DashboardCountsV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#DashboardCounts" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::dashboard_counts::DashboardCounts>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DashboardCountsV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::dashboard_counts::DashboardCounts as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DashboardCountsV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DashboardCountsV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#DashboardCounts" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::dashboard_counts::DashboardCounts>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DashboardCountsV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::dashboard_counts::DashboardCounts>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklinks::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLinks#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLinksErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLinksErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLinks#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklinks::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinksErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklinks::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLinksErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLinksErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLinks#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklinks::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinksErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklinks::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadchunk::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadChunkErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadChunkErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadchunk::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadChunkErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadchunk::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadChunkErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadChunkErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadChunk#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadchunk::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadChunkErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadchunk::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::wait::Wait {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Wait" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct WaitV1_0_0BinCodec;
impl BaboonAnyBinCodec for WaitV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Wait" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::wait::Wait>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("WaitV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::wait::Wait as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct WaitV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for WaitV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Wait" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::wait::Wait>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("WaitV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::wait::Wait>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::getversioninfo::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/getVersionInfo#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceGetVersionInfoInV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceGetVersionInfoInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/getVersionInfo#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::getversioninfo::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceGetVersionInfoInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::getversioninfo::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceGetVersionInfoInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceGetVersionInfoInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/getVersionInfo#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::getversioninfo::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceGetVersionInfoInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::getversioninfo::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::budget::Budget {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Budget" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct BudgetV1_0_0BinCodec;
impl BaboonAnyBinCodec for BudgetV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Budget" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::budget::Budget>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("BudgetV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::budget::Budget as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct BudgetV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for BudgetV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Budget" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::budget::Budget>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("BudgetV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::budget::Budget>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifact::Artifact {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Artifact" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Artifact" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact::Artifact>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact::Artifact as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Artifact" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact::Artifact>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact::Artifact>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectlist::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectList#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectListErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectListErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectList#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectlist::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectListErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectlist::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectListErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectListErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectList#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectlist::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectListErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectlist::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::decisionservice::taskdecisions::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/DecisionService/taskDecisions#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DecisionServiceTaskDecisionsInV1_0_0BinCodec;
impl BaboonAnyBinCodec for DecisionServiceTaskDecisionsInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskDecisions#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskdecisions::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskDecisionsInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskdecisions::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DecisionServiceTaskDecisionsInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DecisionServiceTaskDecisionsInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskDecisions#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskdecisions::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskDecisionsInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskdecisions::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactupdate::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUpdateOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUpdateOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactupdate::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUpdateOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactupdate::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUpdateOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUpdateOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactupdate::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUpdateOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactupdate::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::pass_reference::PassReference {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#PassReference" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct PassReferenceV1_0_0BinCodec;
impl BaboonAnyBinCodec for PassReferenceV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#PassReference" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::pass_reference::PassReference>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("PassReferenceV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::pass_reference::PassReference as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct PassReferenceV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for PassReferenceV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#PassReference" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::pass_reference::PassReference>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("PassReferenceV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::pass_reference::PassReference>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowresume::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowResume#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowResumeErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowResumeErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowResume#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowresume::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowResumeErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowresume::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowResumeErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowResumeErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowResume#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowresume::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowResumeErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowresume::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassassertidle::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassAssertIdleInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassAssertIdleInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassassertidle::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAssertIdleInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassassertidle::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassAssertIdleInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassAssertIdleInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassassertidle::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAssertIdleInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassassertidle::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_ref::TaskRef {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskRef" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskRefV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskRefV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskRef" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_ref::TaskRef>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskRefV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_ref::TaskRef as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskRefV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskRefV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskRef" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_ref::TaskRef>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskRefV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_ref::TaskRef>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstartpass::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStartPass#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStartPassErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStartPassErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStartPass#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstartpass::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartPassErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstartpass::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStartPassErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStartPassErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStartPass#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstartpass::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartPassErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstartpass::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::continuation::Continuation {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Continuation" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ContinuationV1_0_0BinCodec;
impl BaboonAnyBinCodec for ContinuationV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Continuation" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::continuation::Continuation>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContinuationV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::continuation::Continuation as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ContinuationV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ContinuationV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Continuation" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::continuation::Continuation>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContinuationV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::continuation::Continuation>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_counts::TaskCounts {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskCounts" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskCountsV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskCountsV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskCounts" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_counts::TaskCounts>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskCountsV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_counts::TaskCounts as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskCountsV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskCountsV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskCounts" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_counts::TaskCounts>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskCountsV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_counts::TaskCounts>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklog::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLog#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLogErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLogErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLog#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklog::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLogErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklog::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLogErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLogErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLog#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklog::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLogErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklog::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstatus::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStatus#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStatusErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStatusErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStatus#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstatus::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStatusErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstatus::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStatusErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStatusErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStatus#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstatus::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStatusErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstatus::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::branch_counts::BranchCounts {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#BranchCounts" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct BranchCountsV1_0_0BinCodec;
impl BaboonAnyBinCodec for BranchCountsV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#BranchCounts" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::branch_counts::BranchCounts>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("BranchCountsV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::branch_counts::BranchCounts as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct BranchCountsV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for BranchCountsV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#BranchCounts" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::branch_counts::BranchCounts>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("BranchCountsV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::branch_counts::BranchCounts>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowclose::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowClose#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowCloseErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowCloseErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowClose#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowclose::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowCloseErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowclose::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowCloseErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowCloseErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowClose#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowclose::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowCloseErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowclose::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::event_data::EventData {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#EventData" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct EventDataV1_0_0BinCodec;
impl BaboonAnyBinCodec for EventDataV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#EventData" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::event_data::EventData>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("EventDataV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::event_data::EventData as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct EventDataV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for EventDataV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#EventData" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::event_data::EventData>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("EventDataV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::event_data::EventData>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::open_pass::OpenPass {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#OpenPass" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct OpenPassV1_0_0BinCodec;
impl BaboonAnyBinCodec for OpenPassV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#OpenPass" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::open_pass::OpenPass>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("OpenPassV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::open_pass::OpenPass as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct OpenPassV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for OpenPassV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#OpenPass" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::open_pass::OpenPass>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("OpenPassV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::open_pass::OpenPass>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::move_::Move {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Move" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct MoveV1_0_0BinCodec;
impl BaboonAnyBinCodec for MoveV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Move" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::move_::Move>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("MoveV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::move_::Move as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct MoveV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for MoveV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Move" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::move_::Move>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("MoveV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::move_::Move>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstatus::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStatus#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStatusInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStatusInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStatus#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstatus::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStatusInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstatus::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStatusInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStatusInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStatus#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstatus::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStatusInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstatus::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactadd::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactAdd#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactAddOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactAddOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactAdd#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactadd::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactAddOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactadd::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactAddOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactAddOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactAdd#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactadd::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactAddOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactadd::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::decisionservice::taskanswer::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/DecisionService/taskAnswer#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DecisionServiceTaskAnswerOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for DecisionServiceTaskAnswerOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskAnswer#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskanswer::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskAnswerOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskanswer::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DecisionServiceTaskAnswerOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DecisionServiceTaskAnswerOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskAnswer#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskanswer::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskAnswerOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskanswer::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::listed_link::ListedLink {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ListedLink" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ListedLinkV1_0_0BinCodec;
impl BaboonAnyBinCodec for ListedLinkV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ListedLink" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::listed_link::ListedLink>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ListedLinkV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::listed_link::ListedLink as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ListedLinkV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ListedLinkV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ListedLink" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::listed_link::ListedLink>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ListedLinkV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::listed_link::ListedLink>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::budget_receipt::BudgetReceipt {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#BudgetReceipt" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct BudgetReceiptV1_0_0BinCodec;
impl BaboonAnyBinCodec for BudgetReceiptV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#BudgetReceipt" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::budget_receipt::BudgetReceipt>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("BudgetReceiptV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::budget_receipt::BudgetReceipt as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct BudgetReceiptV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for BudgetReceiptV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#BudgetReceipt" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::budget_receipt::BudgetReceipt>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("BudgetReceiptV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::budget_receipt::BudgetReceipt>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::context_pass::ContextPass {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ContextPass" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ContextPassV1_0_0BinCodec;
impl BaboonAnyBinCodec for ContextPassV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextPass" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_pass::ContextPass>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextPassV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_pass::ContextPass as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ContextPassV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ContextPassV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextPass" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_pass::ContextPass>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextPassV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_pass::ContextPass>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::context_finding::ContextFinding {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ContextFinding" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ContextFindingV1_0_0BinCodec;
impl BaboonAnyBinCodec for ContextFindingV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextFinding" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_finding::ContextFinding>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextFindingV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_finding::ContextFinding as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ContextFindingV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ContextFindingV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextFinding" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_finding::ContextFinding>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextFindingV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_finding::ContextFinding>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::previous_flow::PreviousFlow {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#PreviousFlow" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct PreviousFlowV1_0_0BinCodec;
impl BaboonAnyBinCodec for PreviousFlowV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#PreviousFlow" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::previous_flow::PreviousFlow>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("PreviousFlowV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::previous_flow::PreviousFlow as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct PreviousFlowV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for PreviousFlowV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#PreviousFlow" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::previous_flow::PreviousFlow>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("PreviousFlowV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::previous_flow::PreviousFlow>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskread::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskRead#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskReadErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskReadErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskRead#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskread::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReadErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskread::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskReadErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskReadErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskRead#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskread::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReadErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskread::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstartpass::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStartPass#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStartPassInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStartPassInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStartPass#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstartpass::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartPassInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstartpass::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStartPassInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStartPassInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStartPass#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstartpass::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartPassInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstartpass::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasktags::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskTags#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskTagsInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskTagsInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskTags#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasktags::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskTagsInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasktags::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskTagsInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskTagsInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskTags#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasktags::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskTagsInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasktags::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstart::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStart#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStartErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStartErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStart#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstart::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstart::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStartErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStartErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStart#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstart::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstart::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowclose::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowClose#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowCloseInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowCloseInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowClose#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowclose::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowCloseInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowclose::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowCloseInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowCloseInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowClose#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowclose::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowCloseInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowclose::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::activityservice::recap::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ActivityService/recap#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ActivityServiceRecapOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ActivityServiceRecapOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/recap#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::recap::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceRecapOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::recap::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ActivityServiceRecapOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ActivityServiceRecapOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/recap#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::recap::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceRecapOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::recap::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskmove::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskMove#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskMoveInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskMoveInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskMove#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskmove::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskMoveInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskmove::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskMoveInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskMoveInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskMove#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskmove::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskMoveInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskmove::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactread::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactRead#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactReadOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactReadOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRead#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactread::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactReadOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactread::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactReadOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactReadOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRead#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactread::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactReadOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactread::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactdelete::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactDelete#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactDeleteInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactDeleteInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactDelete#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactdelete::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactDeleteInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactdelete::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactDeleteInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactDeleteInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactDelete#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactdelete::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactDeleteInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactdelete::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskread::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskRead#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskReadOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskReadOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskRead#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskread::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReadOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskread::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskReadOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskReadOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskRead#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskread::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReadOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskread::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifact_version::ArtifactVersion {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ArtifactVersion" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactVersionV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactVersionV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArtifactVersion" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact_version::ArtifactVersion>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactVersionV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact_version::ArtifactVersion as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactVersionV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactVersionV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArtifactVersion" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact_version::ArtifactVersion>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactVersionV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact_version::ArtifactVersion>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactread::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactRead#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactReadErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactReadErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRead#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactread::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactReadErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactread::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactReadErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactReadErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRead#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactread::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactReadErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactread::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskadd::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskAdd#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskAddInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskAddInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskAdd#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskadd::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskAddInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskadd::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskAddInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskAddInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskAdd#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskadd::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskAddInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskadd::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::activityservice::recap::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ActivityService/recap#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ActivityServiceRecapErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ActivityServiceRecapErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/recap#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::recap::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceRecapErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::recap::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ActivityServiceRecapErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ActivityServiceRecapErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/recap#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::recap::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceRecapErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::recap::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactlink::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactLink#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactLinkInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactLinkInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactLink#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlink::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactLinkInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlink::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactLinkInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactLinkInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactLink#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlink::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactLinkInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlink::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskcontext::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskContext#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskContextErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskContextErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskContext#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskcontext::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskContextErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskcontext::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskContextErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskContextErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskContext#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskcontext::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskContextErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskcontext::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectremove::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectRemove#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectRemoveErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectRemoveErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectRemove#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectremove::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectRemoveErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectremove::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectRemoveErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectRemoveErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectRemove#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectremove::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectRemoveErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectremove::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectresolve::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectResolve#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectResolveOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectResolveOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectResolve#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectresolve::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectResolveOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectresolve::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectResolveOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectResolveOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectResolve#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectresolve::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectResolveOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectresolve::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::highlight::Highlight {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Highlight" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct HighlightV1_0_0BinCodec;
impl BaboonAnyBinCodec for HighlightV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Highlight" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::highlight::Highlight>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("HighlightV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::highlight::Highlight as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct HighlightV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for HighlightV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Highlight" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::highlight::Highlight>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("HighlightV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::highlight::Highlight>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_summary::TaskSummary {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskSummary" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskSummaryV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskSummaryV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskSummary" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_summary::TaskSummary>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskSummaryV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_summary::TaskSummary as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskSummaryV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskSummaryV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskSummary" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_summary::TaskSummary>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskSummaryV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_summary::TaskSummary>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassadvance::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassAdvance#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassAdvanceOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassAdvanceOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAdvance#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassadvance::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAdvanceOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassadvance::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassAdvanceOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassAdvanceOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAdvance#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassadvance::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAdvanceOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassadvance::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactremove::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactRemove#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactRemoveOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactRemoveOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRemove#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactremove::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactRemoveOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactremove::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactRemoveOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactRemoveOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRemove#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactremove::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactRemoveOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactremove::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskprojects::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskProjects#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskProjectsErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskProjectsErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskProjects#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskprojects::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskProjectsErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskprojects::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskProjectsErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskProjectsErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskProjects#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskprojects::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskProjectsErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskprojects::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::project_summary::ProjectSummary {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ProjectSummary" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectSummaryV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectSummaryV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ProjectSummary" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::project_summary::ProjectSummary>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectSummaryV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::project_summary::ProjectSummary as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectSummaryV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectSummaryV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ProjectSummary" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::project_summary::ProjectSummary>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectSummaryV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::project_summary::ProjectSummary>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_note::TaskNote {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskNote" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskNoteV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskNoteV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskNote" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_note::TaskNote>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskNoteV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_note::TaskNote as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskNoteV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskNoteV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskNote" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_note::TaskNote>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskNoteV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_note::TaskNote>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::streams::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/streams#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceStreamsInV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceStreamsInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/streams#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::streams::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceStreamsInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::streams::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceStreamsInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceStreamsInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/streams#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::streams::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceStreamsInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::streams::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::tag_count::TagCount {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TagCount" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TagCountV1_0_0BinCodec;
impl BaboonAnyBinCodec for TagCountV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TagCount" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::tag_count::TagCount>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TagCountV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::tag_count::TagCount as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TagCountV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TagCountV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TagCount" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::tag_count::TagCount>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TagCountV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::tag_count::TagCount>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::note_preview::NotePreview {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#NotePreview" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct NotePreviewV1_0_0BinCodec;
impl BaboonAnyBinCodec for NotePreviewV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#NotePreview" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::note_preview::NotePreview>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("NotePreviewV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::note_preview::NotePreview as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct NotePreviewV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for NotePreviewV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#NotePreview" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::note_preview::NotePreview>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("NotePreviewV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::note_preview::NotePreview>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskreopen::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskReopen#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskReopenInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskReopenInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskReopen#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskreopen::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReopenInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskreopen::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskReopenInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskReopenInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskReopen#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskreopen::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReopenInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskreopen::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_link::TaskLink {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskLink" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskLinkV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskLinkV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskLink" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_link::TaskLink>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskLinkV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_link::TaskLink as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskLinkV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskLinkV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskLink" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_link::TaskLink>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskLinkV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_link::TaskLink>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifact_change::ArtifactChange {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ArtifactChange" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactChangeV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactChangeV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArtifactChange" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact_change::ArtifactChange>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactChangeV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact_change::ArtifactChange as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactChangeV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactChangeV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArtifactChange" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifact_change::ArtifactChange>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactChangeV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifact_change::ArtifactChange>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskshow::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskShow#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskShowOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskShowOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskShow#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskshow::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskShowOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskshow::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskShowOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskShowOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskShow#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskshow::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskShowOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskshow::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowclose::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowClose#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowCloseOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowCloseOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowClose#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowclose::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowCloseOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowclose::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowCloseOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowCloseOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowClose#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowclose::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowCloseOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowclose::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactremove::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactRemove#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactRemoveErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactRemoveErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRemove#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactremove::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactRemoveErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactremove::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactRemoveErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactRemoveErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactRemove#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactremove::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactRemoveErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactremove::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::searchservice::searchread::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/SearchService/searchRead#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct SearchServiceSearchReadInV1_0_0BinCodec;
impl BaboonAnyBinCodec for SearchServiceSearchReadInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchRead#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchread::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchReadInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchread::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct SearchServiceSearchReadInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for SearchServiceSearchReadInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchRead#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchread::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchReadInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchread::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectstatus::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectStatus#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectStatusOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectStatusOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectStatus#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectstatus::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectStatusOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectstatus::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectStatusOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectStatusOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectStatus#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectstatus::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectStatusOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectstatus::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::option_preview::OptionPreview {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#OptionPreview" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct OptionPreviewV1_0_0BinCodec;
impl BaboonAnyBinCodec for OptionPreviewV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#OptionPreview" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::option_preview::OptionPreview>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("OptionPreviewV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::option_preview::OptionPreview as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct OptionPreviewV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for OptionPreviewV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#OptionPreview" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::option_preview::OptionPreview>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("OptionPreviewV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::option_preview::OptionPreview>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::streams::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/streams#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceStreamsErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceStreamsErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/streams#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::streams::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceStreamsErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::streams::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceStreamsErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceStreamsErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/streams#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::streams::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceStreamsErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::streams::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklinks::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLinks#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLinksOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLinksOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLinks#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklinks::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinksOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklinks::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLinksOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLinksOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLinks#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklinks::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinksOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklinks::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectlist::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectList#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectListOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectListOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectList#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectlist::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectListOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectlist::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectListOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectListOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectList#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectlist::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectListOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectlist::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectresolve::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectResolve#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectResolveInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectResolveInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectResolve#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectresolve::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectResolveInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectresolve::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectResolveInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectResolveInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectResolve#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectresolve::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectResolveInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectresolve::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadbegin::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadBeginInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadBeginInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadbegin::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadBeginInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadbegin::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadBeginInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadBeginInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadbegin::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadBeginInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadbegin::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassadvance::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassAdvance#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassAdvanceErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassAdvanceErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAdvance#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassadvance::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAdvanceErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassadvance::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassAdvanceErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassAdvanceErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAdvance#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassadvance::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAdvanceErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassadvance::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectadd::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectAdd#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectAddErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectAddErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectAdd#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectadd::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectAddErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectadd::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectAddErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectAddErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectAdd#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectadd::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectAddErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectadd::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklog::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLog#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLogOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLogOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLog#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklog::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLogOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklog::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLogOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLogOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLog#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklog::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLogOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklog::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskupdatebulk::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUpdateBulkErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUpdateBulkErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdatebulk::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateBulkErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdatebulk::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUpdateBulkErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUpdateBulkErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdatebulk::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateBulkErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdatebulk::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklog::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLog#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLogInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLogInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLog#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklog::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLogInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklog::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLogInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLogInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLog#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklog::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLogInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklog::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::context_decision::ContextDecision {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ContextDecision" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ContextDecisionV1_0_0BinCodec;
impl BaboonAnyBinCodec for ContextDecisionV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextDecision" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_decision::ContextDecision>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextDecisionV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_decision::ContextDecision as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ContextDecisionV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ContextDecisionV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextDecision" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_decision::ContextDecision>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextDecisionV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_decision::ContextDecision>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadstatus::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadStatusInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadStatusInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadstatus::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadStatusInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadstatus::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadStatusInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadStatusInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadstatus::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadStatusInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadstatus::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskreopen::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskReopen#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskReopenOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskReopenOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskReopen#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskreopen::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReopenOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskreopen::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskReopenOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskReopenOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskReopen#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskreopen::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReopenOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskreopen::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::settings::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/settings#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceSettingsInV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceSettingsInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/settings#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::settings::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceSettingsInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::settings::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceSettingsInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceSettingsInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/settings#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::settings::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceSettingsInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::settings::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpause::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPause#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPauseOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPauseOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPause#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpause::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPauseOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpause::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPauseOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPauseOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPause#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpause::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPauseOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpause::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactupdate::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUpdateInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUpdateInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactupdate::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUpdateInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactupdate::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUpdateInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUpdateInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactupdate::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUpdateInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactupdate::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassadvance::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassAdvance#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassAdvanceInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassAdvanceInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAdvance#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassadvance::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAdvanceInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassadvance::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassAdvanceInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassAdvanceInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAdvance#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassadvance::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAdvanceInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassadvance::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::pending_decision::PendingDecision {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#PendingDecision" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct PendingDecisionV1_0_0BinCodec;
impl BaboonAnyBinCodec for PendingDecisionV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#PendingDecision" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::pending_decision::PendingDecision>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("PendingDecisionV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::pending_decision::PendingDecision as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct PendingDecisionV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for PendingDecisionV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#PendingDecision" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::pending_decision::PendingDecision>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("PendingDecisionV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::pending_decision::PendingDecision>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactlist::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactList#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactListOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactListOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactList#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlist::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactListOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlist::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactListOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactListOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactList#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlist::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactListOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlist::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::text_change::TextChange {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TextChange" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TextChangeV1_0_0BinCodec;
impl BaboonAnyBinCodec for TextChangeV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TextChange" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::text_change::TextChange>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TextChangeV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::text_change::TextChange as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TextChangeV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TextChangeV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TextChange" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::text_change::TextChange>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TextChangeV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::text_change::TextChange>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklink::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLink#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLinkInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLinkInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLink#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklink::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinkInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklink::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLinkInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLinkInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLink#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklink::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinkInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklink::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskhistory::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskHistory#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskHistoryOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskHistoryOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskHistory#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskhistory::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskHistoryOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskhistory::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskHistoryOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskHistoryOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskHistory#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskhistory::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskHistoryOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskhistory::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowlist::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowList#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowListOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowListOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowList#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowlist::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowListOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowlist::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowListOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowListOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowList#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowlist::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowListOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowlist::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactdelete::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactDelete#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactDeleteErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactDeleteErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactDelete#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactdelete::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactDeleteErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactdelete::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactDeleteErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactDeleteErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactDelete#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactdelete::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactDeleteErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactdelete::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectstatus::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectStatus#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectStatusErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectStatusErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectStatus#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectstatus::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectStatusErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectstatus::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectStatusErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectStatusErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectStatus#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectstatus::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectStatusErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectstatus::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectstatus::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectStatus#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectStatusInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectStatusInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectStatus#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectstatus::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectStatusInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectstatus::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectStatusInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectStatusInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectStatus#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectstatus::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectStatusInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectstatus::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::link_peer::LinkPeer {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#LinkPeer" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct LinkPeerV1_0_0BinCodec;
impl BaboonAnyBinCodec for LinkPeerV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#LinkPeer" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::link_peer::LinkPeer>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("LinkPeerV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::link_peer::LinkPeer as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct LinkPeerV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for LinkPeerV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#LinkPeer" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::link_peer::LinkPeer>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("LinkPeerV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::link_peer::LinkPeer>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowawait::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowAwait#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowAwaitErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowAwaitErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowAwait#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowawait::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowAwaitErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowawait::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowAwaitErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowAwaitErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowAwait#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowawait::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowAwaitErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowawait::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_patch::TaskPatch {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskPatch" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskPatchV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskPatchV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskPatch" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_patch::TaskPatch>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskPatchV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_patch::TaskPatch as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskPatchV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskPatchV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskPatch" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_patch::TaskPatch>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskPatchV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_patch::TaskPatch>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::search_hit::SearchHit {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#SearchHit" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct SearchHitV1_0_0BinCodec;
impl BaboonAnyBinCodec for SearchHitV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#SearchHit" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::search_hit::SearchHit>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchHitV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::search_hit::SearchHit as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct SearchHitV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for SearchHitV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#SearchHit" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::search_hit::SearchHit>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchHitV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::search_hit::SearchHit>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectresolve::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectResolve#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectResolveErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectResolveErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectResolve#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectresolve::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectResolveErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectresolve::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectResolveErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectResolveErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectResolve#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectresolve::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectResolveErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectresolve::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::searchservice::searchquery::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/SearchService/searchQuery#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct SearchServiceSearchQueryOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for SearchServiceSearchQueryOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchQuery#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchquery::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchQueryOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchquery::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct SearchServiceSearchQueryOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for SearchServiceSearchQueryOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/SearchService/searchQuery#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::searchservice::searchquery::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("SearchServiceSearchQueryOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::searchservice::searchquery::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskreopen::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskReopen#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskReopenErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskReopenErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskReopen#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskreopen::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReopenErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskreopen::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskReopenErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskReopenErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskReopen#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskreopen::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskReopenErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskreopen::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactlink::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactLink#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactLinkErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactLinkErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactLink#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlink::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactLinkErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlink::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactLinkErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactLinkErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactLink#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlink::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactLinkErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlink::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::failure::Failure {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Failure" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FailureV1_0_0BinCodec;
impl BaboonAnyBinCodec for FailureV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Failure" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::failure::Failure>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FailureV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::failure::Failure as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FailureV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FailureV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Failure" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::failure::Failure>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FailureV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::failure::Failure>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flow_summary::FlowSummary {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#FlowSummary" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowSummaryV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowSummaryV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#FlowSummary" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flow_summary::FlowSummary>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowSummaryV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flow_summary::FlowSummary as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowSummaryV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowSummaryV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#FlowSummary" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flow_summary::FlowSummary>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowSummaryV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flow_summary::FlowSummary>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactupdate::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUpdateErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUpdateErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactupdate::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUpdateErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactupdate::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUpdateErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUpdateErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUpdate#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactupdate::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUpdateErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactupdate::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstart::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStart#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStartOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStartOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStart#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstart::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstart::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStartOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStartOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStart#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstart::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstart::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::failure_detail::FailureDetail {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#FailureDetail" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FailureDetailV1_0_0BinCodec;
impl BaboonAnyBinCodec for FailureDetailV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#FailureDetail" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::failure_detail::FailureDetail>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FailureDetailV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::failure_detail::FailureDetail as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FailureDetailV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FailureDetailV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#FailureDetail" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::failure_detail::FailureDetail>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FailureDetailV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::failure_detail::FailureDetail>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadbegin::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadBeginErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadBeginErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadbegin::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadBeginErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadbegin::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadBeginErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadBeginErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadBegin#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadbegin::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadBeginErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadbegin::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassassertidle::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassAssertIdleOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassAssertIdleOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassassertidle::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAssertIdleOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassassertidle::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassAssertIdleOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassAssertIdleOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassAssertIdle#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassassertidle::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassAssertIdleOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassassertidle::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::statusservice::settings::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/StatusService/settings#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct StatusServiceSettingsErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for StatusServiceSettingsErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/settings#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::settings::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceSettingsErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::settings::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct StatusServiceSettingsErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for StatusServiceSettingsErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/StatusService/settings#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::statusservice::settings::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("StatusServiceSettingsErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::statusservice::settings::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::decisionservice::taskdecisions::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/DecisionService/taskDecisions#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DecisionServiceTaskDecisionsErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for DecisionServiceTaskDecisionsErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskDecisions#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskdecisions::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskDecisionsErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskdecisions::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DecisionServiceTaskDecisionsErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DecisionServiceTaskDecisionsErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskDecisions#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskdecisions::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskDecisionsErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskdecisions::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskunlink::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUnlink#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUnlinkErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUnlinkErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUnlink#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskunlink::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUnlinkErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskunlink::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUnlinkErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUnlinkErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUnlink#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskunlink::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUnlinkErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskunlink::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::author::Author {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Author" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct AuthorV1_0_0BinCodec;
impl BaboonAnyBinCodec for AuthorV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Author" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::author::Author>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("AuthorV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::author::Author as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct AuthorV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for AuthorV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Author" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::author::Author>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("AuthorV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::author::Author>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactshow::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactShow#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactShowOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactShowOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactShow#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactshow::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactShowOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactshow::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactShowOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactShowOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactShow#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactshow::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactShowOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactshow::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskhistory::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskHistory#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskHistoryInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskHistoryInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskHistory#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskhistory::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskHistoryInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskhistory::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskHistoryInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskHistoryInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskHistory#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskhistory::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskHistoryInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskhistory::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::activityservice::timeline::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ActivityService/timeline#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ActivityServiceTimelineOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ActivityServiceTimelineOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/timeline#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::timeline::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceTimelineOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::timeline::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ActivityServiceTimelineOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ActivityServiceTimelineOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/timeline#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::timeline::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceTimelineOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::timeline::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasknote::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskNote#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskNoteErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskNoteErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskNote#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasknote::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskNoteErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasknote::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskNoteErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskNoteErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskNote#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasknote::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskNoteErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasknote::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskdelete::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskDelete#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskDeleteOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskDeleteOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskDelete#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskdelete::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskDeleteOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskdelete::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskDeleteOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskDeleteOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskDelete#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskdelete::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskDeleteOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskdelete::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskprojects::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskProjects#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskProjectsOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskProjectsOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskProjects#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskprojects::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskProjectsOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskprojects::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskProjectsOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskProjectsOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskProjects#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskprojects::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskProjectsOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskprojects::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskunlink::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUnlink#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUnlinkInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUnlinkInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUnlink#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskunlink::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUnlinkInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskunlink::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUnlinkInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUnlinkInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUnlink#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskunlink::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUnlinkInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskunlink::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::upload_status_info::UploadStatusInfo {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#UploadStatusInfo" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct UploadStatusInfoV1_0_0BinCodec;
impl BaboonAnyBinCodec for UploadStatusInfoV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#UploadStatusInfo" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::upload_status_info::UploadStatusInfo>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("UploadStatusInfoV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::upload_status_info::UploadStatusInfo as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct UploadStatusInfoV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for UploadStatusInfoV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#UploadStatusInfo" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::upload_status_info::UploadStatusInfo>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("UploadStatusInfoV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::upload_status_info::UploadStatusInfo>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::context_flow::ContextFlow {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ContextFlow" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ContextFlowV1_0_0BinCodec;
impl BaboonAnyBinCodec for ContextFlowV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextFlow" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_flow::ContextFlow>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextFlowV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_flow::ContextFlow as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ContextFlowV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ContextFlowV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextFlow" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_flow::ContextFlow>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextFlowV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_flow::ContextFlow>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactdelete::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactDelete#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactDeleteOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactDeleteOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactDelete#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactdelete::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactDeleteOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactdelete::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactDeleteOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactDeleteOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactDelete#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactdelete::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactDeleteOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactdelete::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowlist::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowList#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowListInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowListInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowList#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowlist::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowListInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowlist::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowListInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowListInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowList#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowlist::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowListInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowlist::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowresume::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowResume#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowResumeInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowResumeInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowResume#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowresume::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowResumeInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowresume::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowResumeInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowResumeInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowResume#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowresume::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowResumeInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowresume::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklist::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskList#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskListErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskListErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskList#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklist::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskListErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklist::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskListErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskListErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskList#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklist::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskListErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklist::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::activityservice::timeline::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ActivityService/timeline#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ActivityServiceTimelineInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ActivityServiceTimelineInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/timeline#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::timeline::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceTimelineInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::timeline::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ActivityServiceTimelineInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ActivityServiceTimelineInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/timeline#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::timeline::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceTimelineInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::timeline::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskshow::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskShow#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskShowErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskShowErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskShow#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskshow::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskShowErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskshow::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskShowErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskShowErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskShow#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskshow::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskShowErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskshow::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasktags::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskTags#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskTagsErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskTagsErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskTags#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasktags::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskTagsErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasktags::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskTagsErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskTagsErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskTags#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasktags::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskTagsErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasktags::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::archive_info::ArchiveInfo {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ArchiveInfo" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArchiveInfoV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArchiveInfoV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArchiveInfo" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::archive_info::ArchiveInfo>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArchiveInfoV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::archive_info::ArchiveInfo as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArchiveInfoV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArchiveInfoV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ArchiveInfo" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::archive_info::ArchiveInfo>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArchiveInfoV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::archive_info::ArchiveInfo>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasknote::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskNote#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskNoteInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskNoteInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskNote#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasknote::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskNoteInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasknote::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskNoteInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskNoteInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskNote#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasknote::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskNoteInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasknote::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::answer::Answer {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Answer" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct AnswerV1_0_0BinCodec;
impl BaboonAnyBinCodec for AnswerV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Answer" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::answer::Answer>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("AnswerV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::answer::Answer as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct AnswerV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for AnswerV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Answer" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::answer::Answer>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("AnswerV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::answer::Answer>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectremove::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectRemove#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectRemoveOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectRemoveOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectRemove#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectremove::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectRemoveOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectremove::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectRemoveOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectRemoveOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectRemove#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectremove::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectRemoveOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectremove::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadfinish::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadFinishInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadFinishInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadfinish::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadFinishInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadfinish::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadFinishInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadFinishInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadfinish::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadFinishInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadfinish::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactshow::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactShow#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactShowInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactShowInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactShow#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactshow::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactShowInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactshow::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactShowInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactShowInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactShow#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactshow::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactShowInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactshow::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskadd::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskAdd#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskAddErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskAddErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskAdd#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskadd::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskAddErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskadd::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskAddErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskAddErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskAdd#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskadd::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskAddErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskadd::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowstart::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowStart#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowStartInV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowStartInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStart#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstart::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstart::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowStartInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowStartInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowStart#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowstart::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowStartInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowstart::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowlist::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowList#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowListErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowListErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowList#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowlist::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowListErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowlist::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowListErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowListErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowList#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowlist::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowListErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowlist::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::unavailable_source::UnavailableSource {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#UnavailableSource" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct UnavailableSourceV1_0_0BinCodec;
impl BaboonAnyBinCodec for UnavailableSourceV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#UnavailableSource" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::unavailable_source::UnavailableSource>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("UnavailableSourceV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::unavailable_source::UnavailableSource as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct UnavailableSourceV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for UnavailableSourceV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#UnavailableSource" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::unavailable_source::UnavailableSource>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("UnavailableSourceV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::unavailable_source::UnavailableSource>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::context_evidence::ContextEvidence {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#ContextEvidence" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ContextEvidenceV1_0_0BinCodec;
impl BaboonAnyBinCodec for ContextEvidenceV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextEvidence" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_evidence::ContextEvidence>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextEvidenceV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_evidence::ContextEvidence as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ContextEvidenceV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ContextEvidenceV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#ContextEvidence" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::context_evidence::ContextEvidence>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ContextEvidenceV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::context_evidence::ContextEvidence>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectlist::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectList#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectListInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectListInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectList#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectlist::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectListInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectlist::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectListInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectListInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectList#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectlist::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectListInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectlist::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactlink::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactLink#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactLinkOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactLinkOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactLink#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlink::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactLinkOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlink::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactLinkOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactLinkOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactLink#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlink::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactLinkOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlink::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactlist::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactList#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactListInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactListInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactList#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlist::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactListInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlist::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactListInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactListInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactList#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactlist::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactListInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactlist::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadfinish::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadFinishOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadFinishOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadfinish::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadFinishOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadfinish::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadFinishOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadFinishOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadFinish#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadfinish::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadFinishOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadfinish::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskupdatebulk::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUpdateBulkInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUpdateBulkInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdatebulk::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateBulkInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdatebulk::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUpdateBulkInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUpdateBulkInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdateBulk#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdatebulk::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateBulkInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdatebulk::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::unavailable_project::UnavailableProject {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#UnavailableProject" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct UnavailableProjectV1_0_0BinCodec;
impl BaboonAnyBinCodec for UnavailableProjectV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#UnavailableProject" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::unavailable_project::UnavailableProject>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("UnavailableProjectV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::unavailable_project::UnavailableProject as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct UnavailableProjectV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for UnavailableProjectV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#UnavailableProject" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::unavailable_project::UnavailableProject>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("UnavailableProjectV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::unavailable_project::UnavailableProject>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_status_history::TaskStatusHistory {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskStatusHistory" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskStatusHistoryV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskStatusHistoryV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskStatusHistory" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_status_history::TaskStatusHistory>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskStatusHistoryV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_status_history::TaskStatusHistory as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskStatusHistoryV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskStatusHistoryV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskStatusHistory" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_status_history::TaskStatusHistory>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskStatusHistoryV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_status_history::TaskStatusHistory>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::attention_item::AttentionItem {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#AttentionItem" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct AttentionItemV1_0_0BinCodec;
impl BaboonAnyBinCodec for AttentionItemV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#AttentionItem" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::attention_item::AttentionItem>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("AttentionItemV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::attention_item::AttentionItem as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct AttentionItemV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for AttentionItemV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#AttentionItem" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::attention_item::AttentionItem>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("AttentionItemV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::attention_item::AttentionItem>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::more_attention::MoreAttention {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#MoreAttention" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct MoreAttentionV1_0_0BinCodec;
impl BaboonAnyBinCodec for MoreAttentionV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#MoreAttention" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::more_attention::MoreAttention>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("MoreAttentionV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::more_attention::MoreAttention as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct MoreAttentionV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for MoreAttentionV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#MoreAttention" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::more_attention::MoreAttention>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("MoreAttentionV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::more_attention::MoreAttention>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::decision_summary::DecisionSummary {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#DecisionSummary" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DecisionSummaryV1_0_0BinCodec;
impl BaboonAnyBinCodec for DecisionSummaryV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#DecisionSummary" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decision_summary::DecisionSummary>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionSummaryV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decision_summary::DecisionSummary as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DecisionSummaryV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DecisionSummaryV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#DecisionSummary" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decision_summary::DecisionSummary>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionSummaryV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decision_summary::DecisionSummary>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::projectservice::projectadd::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ProjectService/projectAdd#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ProjectServiceProjectAddInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ProjectServiceProjectAddInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectAdd#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectadd::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectAddInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectadd::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ProjectServiceProjectAddInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ProjectServiceProjectAddInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ProjectService/projectAdd#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::projectservice::projectadd::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ProjectServiceProjectAddInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::projectservice::projectadd::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_receipt::TaskReceipt {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskReceipt" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskReceiptV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskReceiptV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskReceipt" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_receipt::TaskReceipt>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskReceiptV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_receipt::TaskReceipt as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskReceiptV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskReceiptV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskReceipt" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_receipt::TaskReceipt>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskReceiptV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_receipt::TaskReceipt>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskupdate::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskUpdate#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskUpdateErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskUpdateErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdate#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdate::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdate::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskUpdateErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskUpdateErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskUpdate#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskupdate::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskUpdateErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskupdate::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::flowservice::flowpassreserve::out::Out {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/FlowService/flowPassReserve#out" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct FlowServiceFlowPassReserveOutV1_0_0BinCodec;
impl BaboonAnyBinCodec for FlowServiceFlowPassReserveOutV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassReserve#out" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassreserve::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassReserveOutV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassreserve::out::Out as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct FlowServiceFlowPassReserveOutV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for FlowServiceFlowPassReserveOutV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/FlowService/flowPassReserve#out" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::flowservice::flowpassreserve::out::Out>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("FlowServiceFlowPassReserveOutV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::flowservice::flowpassreserve::out::Out>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::task_status_change::TaskStatusChange {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#TaskStatusChange" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskStatusChangeV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskStatusChangeV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskStatusChange" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_status_change::TaskStatusChange>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskStatusChangeV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_status_change::TaskStatusChange as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskStatusChangeV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskStatusChangeV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#TaskStatusChange" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::task_status_change::TaskStatusChange>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskStatusChangeV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::task_status_change::TaskStatusChange>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskarchive::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskArchive#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskArchiveErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskArchiveErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskArchive#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskarchive::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskArchiveErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskarchive::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskArchiveErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskArchiveErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskArchive#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskarchive::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskArchiveErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskarchive::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::activityservice::recap::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ActivityService/recap#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ActivityServiceRecapInV1_0_0BinCodec;
impl BaboonAnyBinCodec for ActivityServiceRecapInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/recap#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::recap::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceRecapInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::recap::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ActivityServiceRecapInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ActivityServiceRecapInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ActivityService/recap#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::activityservice::recap::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ActivityServiceRecapInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::activityservice::recap::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::tasklinks::input::In {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskLinks#in" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskLinksInV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskLinksInV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLinks#in" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklinks::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinksInV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklinks::input::In as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskLinksInV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskLinksInV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskLinks#in" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::tasklinks::input::In>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskLinksInV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::tasklinks::input::In>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::artifactservice::artifactuploadstatus::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct ArtifactServiceArtifactUploadStatusErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for ArtifactServiceArtifactUploadStatusErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadstatus::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadStatusErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadstatus::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct ArtifactServiceArtifactUploadStatusErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for ArtifactServiceArtifactUploadStatusErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/ArtifactService/artifactUploadStatus#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::artifactservice::artifactuploadstatus::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("ArtifactServiceArtifactUploadStatusErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::artifactservice::artifactuploadstatus::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::decisionservice::taskanswer::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/DecisionService/taskAnswer#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct DecisionServiceTaskAnswerErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for DecisionServiceTaskAnswerErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskAnswer#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskanswer::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskAnswerErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskanswer::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct DecisionServiceTaskAnswerErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for DecisionServiceTaskAnswerErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/DecisionService/taskAnswer#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::decisionservice::taskanswer::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("DecisionServiceTaskAnswerErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::decisionservice::taskanswer::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::taskservice::taskmove::err::Err {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/TaskService/taskMove#err" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct TaskServiceTaskMoveErrV1_0_0BinCodec;
impl BaboonAnyBinCodec for TaskServiceTaskMoveErrV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskMove#err" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskmove::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskMoveErrV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskmove::err::Err as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct TaskServiceTaskMoveErrV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for TaskServiceTaskMoveErrV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/TaskService/taskMove#err" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::taskservice::taskmove::err::Err>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("TaskServiceTaskMoveErrV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::taskservice::taskmove::err::Err>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
impl BaboonGeneratedDyn for crate::ori::api::event::Event {
    fn baboon_domain_version_dyn(&self) -> &str { "1.0.0" }
    fn baboon_domain_identifier_dyn(&self) -> &str { "ori.api" }
    fn baboon_type_identifier_dyn(&self) -> &str { "ori.api/:#Event" }
    fn baboon_same_in_versions_dyn(&self) -> Vec<String> { vec!["1.0.0".to_string()] }
    fn baboon_first_same_in_version_dyn(&self) -> Option<std::borrow::Cow<'_, str>> { Some(std::borrow::Cow::Borrowed("1.0.0")) }
    fn baboon_forward_readable_dyn(&self) -> Vec<(String, String)> { vec![("1.0.0".to_string(), "identical".to_string())] }
    fn baboon_min_reader_versions_dyn(&self) -> Vec<(String, String)> { vec![("json-additive".to_string(), "1.0.0".to_string()), ("prefix-compact".to_string(), "1.0.0".to_string()), ("prefix-any-mode".to_string(), "1.0.0".to_string()), ("identical".to_string(), "1.0.0".to_string())] }
    fn baboon_min_reader_version_dyn(&self, tier: &str) -> Option<std::borrow::Cow<'_, str>> {
        match tier {
            "json-additive" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-compact" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "prefix-any-mode" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            "identical" => Some(std::borrow::Cow::Borrowed("1.0.0")),
            _ => None,
        }
    }
    fn as_any(&self) -> &dyn std::any::Any { self }
    fn into_any(self: Box<Self>) -> Box<dyn std::any::Any> { self }
}
struct EventV1_0_0BinCodec;
impl BaboonAnyBinCodec for EventV1_0_0BinCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Event" }
    fn encode_dyn(&self, ctx: &BaboonCodecContext, writer: &mut dyn Write, value: &dyn BaboonGeneratedDyn) -> Result<(), crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::event::Event>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("EventV1_0_0BinCodec.encode: wrong type"))?;
        v.encode_ueba(ctx, writer).map_err(|e| crate::any_opaque::BaboonCodecError::encoder_failure(format!("{}", e)))
    }
    fn decode_dyn(&self, ctx: &BaboonCodecContext, reader: &mut dyn Read) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::event::Event as BaboonBinDecode>::decode_ueba(ctx, reader).map_err(|e| crate::any_opaque::BaboonCodecError::decoder_failure(format!("{}", e)))?;
        Ok(Box::new(v))
    }
}
struct EventV1_0_0JsonCodec;
impl BaboonAnyJsonCodec for EventV1_0_0JsonCodec {
    fn type_identifier(&self) -> &str { "ori.api/:#Event" }
    fn encode_json_dyn(&self, ctx: &BaboonCodecContext, value: &dyn BaboonGeneratedDyn) -> Result<serde_json::Value, crate::any_opaque::BaboonCodecError> {
        let v = value.as_any().downcast_ref::<crate::ori::api::event::Event>().ok_or_else(|| crate::any_opaque::BaboonCodecError::encoder_failure("EventV1_0_0JsonCodec.encode: wrong type"))?;
        v.encode_json(ctx)
    }
    fn decode_json_dyn(&self, ctx: &BaboonCodecContext, wire: &serde_json::Value) -> Result<Box<dyn BaboonGeneratedDyn>, crate::any_opaque::BaboonCodecError> {
        let v = <crate::ori::api::event::Event>::decode_json(ctx, wire)?;
        Ok(Box::new(v))
    }
}
struct DomainOriApiV1_0_0Meta;
impl BaboonAnyMeta for DomainOriApiV1_0_0Meta {
    fn same_in_versions(&self, type_id: &str) -> Vec<String> {
        match type_id {
            "ori.api/SearchService/searchQuery#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskProjects#in" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectRemove#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskAdd#out" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskDetail" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/streams#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskDelete#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowBudgetAdopt#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowResume#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskNote#out" => vec!["1.0.0".to_string()],
            "ori.api/:#Coverage" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassAssertIdle#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskList#out" => vec!["1.0.0".to_string()],
            "ori.api/SearchService/searchRead#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStartPass#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactAdd#err" => vec!["1.0.0".to_string()],
            "ori.api/:#Flow" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadStatus#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPause#err" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactRead#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskList#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLink#err" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectAdd#out" => vec!["1.0.0".to_string()],
            "ori.api/:#DatabaseHeader" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactRemove#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUpdate#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskArchive#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassFinish#in" => vec!["1.0.0".to_string()],
            "ori.api/:#ReviewGate" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskShow#in" => vec!["1.0.0".to_string()],
            "ori.api/SearchService/searchRead#err" => vec!["1.0.0".to_string()],
            "ori.api/DecisionService/taskDecisions#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUpdateBulk#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadBegin#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUnlink#out" => vec!["1.0.0".to_string()],
            "ori.api/SearchService/searchQuery#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskContext#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassReserve#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskContext#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowAwait#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassFinish#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLink#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadChunk#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPause#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskArchive#out" => vec!["1.0.0".to_string()],
            "ori.api/ActivityService/timeline#err" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactAdd#in" => vec!["1.0.0".to_string()],
            "ori.api/:#ContextBlocker" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowBudgetAdopt#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskHistory#err" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactShow#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUpdate#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskRead#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassReserve#in" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskTarget" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/settings#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskTags#out" => vec!["1.0.0".to_string()],
            "ori.api/:#ArtifactUpdate" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/getVersionInfo#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowAwait#in" => vec!["1.0.0".to_string()],
            "ori.api/DecisionService/taskAnswer#in" => vec!["1.0.0".to_string()],
            "ori.api/:#ArtifactTarget" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStatus#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowBudgetAdopt#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskDelete#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactList#err" => vec!["1.0.0".to_string()],
            "ori.api/:#ContextTask" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadChunk#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadFinish#err" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/getVersionInfo#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassFinish#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskMove#out" => vec!["1.0.0".to_string()],
            "ori.api/:#DashboardCounts" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLinks#err" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadChunk#err" => vec!["1.0.0".to_string()],
            "ori.api/:#Wait" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/getVersionInfo#in" => vec!["1.0.0".to_string()],
            "ori.api/:#Budget" => vec!["1.0.0".to_string()],
            "ori.api/:#Artifact" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectList#err" => vec!["1.0.0".to_string()],
            "ori.api/DecisionService/taskDecisions#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUpdate#out" => vec!["1.0.0".to_string()],
            "ori.api/:#PassReference" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowResume#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassAssertIdle#in" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskRef" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStartPass#err" => vec!["1.0.0".to_string()],
            "ori.api/:#Continuation" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskCounts" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLog#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStatus#err" => vec!["1.0.0".to_string()],
            "ori.api/:#BranchCounts" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowClose#err" => vec!["1.0.0".to_string()],
            "ori.api/:#EventData" => vec!["1.0.0".to_string()],
            "ori.api/:#OpenPass" => vec!["1.0.0".to_string()],
            "ori.api/:#Move" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStatus#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactAdd#out" => vec!["1.0.0".to_string()],
            "ori.api/DecisionService/taskAnswer#out" => vec!["1.0.0".to_string()],
            "ori.api/:#ListedLink" => vec!["1.0.0".to_string()],
            "ori.api/:#BudgetReceipt" => vec!["1.0.0".to_string()],
            "ori.api/:#ContextPass" => vec!["1.0.0".to_string()],
            "ori.api/:#ContextFinding" => vec!["1.0.0".to_string()],
            "ori.api/:#PreviousFlow" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskRead#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStartPass#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskTags#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStart#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowClose#in" => vec!["1.0.0".to_string()],
            "ori.api/ActivityService/recap#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskMove#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactRead#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactDelete#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskRead#out" => vec!["1.0.0".to_string()],
            "ori.api/:#ArtifactVersion" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactRead#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskAdd#in" => vec!["1.0.0".to_string()],
            "ori.api/ActivityService/recap#err" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactLink#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskContext#err" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectRemove#err" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectResolve#out" => vec!["1.0.0".to_string()],
            "ori.api/:#Highlight" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskSummary" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassAdvance#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactRemove#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskProjects#err" => vec!["1.0.0".to_string()],
            "ori.api/:#ProjectSummary" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskNote" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/streams#in" => vec!["1.0.0".to_string()],
            "ori.api/:#TagCount" => vec!["1.0.0".to_string()],
            "ori.api/:#NotePreview" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskReopen#in" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskLink" => vec!["1.0.0".to_string()],
            "ori.api/:#ArtifactChange" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskShow#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowClose#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactRemove#err" => vec!["1.0.0".to_string()],
            "ori.api/SearchService/searchRead#in" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectStatus#out" => vec!["1.0.0".to_string()],
            "ori.api/:#OptionPreview" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/streams#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLinks#out" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectList#out" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectResolve#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadBegin#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassAdvance#err" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectAdd#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLog#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUpdateBulk#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLog#in" => vec!["1.0.0".to_string()],
            "ori.api/:#ContextDecision" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadStatus#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskReopen#out" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/settings#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPause#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUpdate#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassAdvance#in" => vec!["1.0.0".to_string()],
            "ori.api/:#PendingDecision" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactList#out" => vec!["1.0.0".to_string()],
            "ori.api/:#TextChange" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLink#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskHistory#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowList#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactDelete#err" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectStatus#err" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectStatus#in" => vec!["1.0.0".to_string()],
            "ori.api/:#LinkPeer" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowAwait#err" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskPatch" => vec!["1.0.0".to_string()],
            "ori.api/:#SearchHit" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectResolve#err" => vec!["1.0.0".to_string()],
            "ori.api/SearchService/searchQuery#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskReopen#err" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactLink#err" => vec!["1.0.0".to_string()],
            "ori.api/:#Failure" => vec!["1.0.0".to_string()],
            "ori.api/:#FlowSummary" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUpdate#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStart#out" => vec!["1.0.0".to_string()],
            "ori.api/:#FailureDetail" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadBegin#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassAssertIdle#out" => vec!["1.0.0".to_string()],
            "ori.api/StatusService/settings#err" => vec!["1.0.0".to_string()],
            "ori.api/DecisionService/taskDecisions#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUnlink#err" => vec!["1.0.0".to_string()],
            "ori.api/:#Author" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactShow#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskHistory#in" => vec!["1.0.0".to_string()],
            "ori.api/ActivityService/timeline#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskNote#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskDelete#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskProjects#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUnlink#in" => vec!["1.0.0".to_string()],
            "ori.api/:#UploadStatusInfo" => vec!["1.0.0".to_string()],
            "ori.api/:#ContextFlow" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactDelete#out" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowList#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowResume#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskList#err" => vec!["1.0.0".to_string()],
            "ori.api/ActivityService/timeline#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskShow#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskTags#err" => vec!["1.0.0".to_string()],
            "ori.api/:#ArchiveInfo" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskNote#in" => vec!["1.0.0".to_string()],
            "ori.api/:#Answer" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectRemove#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadFinish#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactShow#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskAdd#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowStart#in" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowList#err" => vec!["1.0.0".to_string()],
            "ori.api/:#UnavailableSource" => vec!["1.0.0".to_string()],
            "ori.api/:#ContextEvidence" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectList#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactLink#out" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactList#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadFinish#out" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUpdateBulk#in" => vec!["1.0.0".to_string()],
            "ori.api/:#UnavailableProject" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskStatusHistory" => vec!["1.0.0".to_string()],
            "ori.api/:#AttentionItem" => vec!["1.0.0".to_string()],
            "ori.api/:#MoreAttention" => vec!["1.0.0".to_string()],
            "ori.api/:#DecisionSummary" => vec!["1.0.0".to_string()],
            "ori.api/ProjectService/projectAdd#in" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskReceipt" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskUpdate#err" => vec!["1.0.0".to_string()],
            "ori.api/FlowService/flowPassReserve#out" => vec!["1.0.0".to_string()],
            "ori.api/:#TaskStatusChange" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskArchive#err" => vec!["1.0.0".to_string()],
            "ori.api/ActivityService/recap#in" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskLinks#in" => vec!["1.0.0".to_string()],
            "ori.api/ArtifactService/artifactUploadStatus#err" => vec!["1.0.0".to_string()],
            "ori.api/DecisionService/taskAnswer#err" => vec!["1.0.0".to_string()],
            "ori.api/TaskService/taskMove#err" => vec!["1.0.0".to_string()],
            "ori.api/:#Event" => vec!["1.0.0".to_string()],
            _ => Vec::new(),
        }
    }
    fn forward_readable_versions(&self, type_id: &str) -> Vec<(String, String)> {
        match type_id {
            "ori.api/SearchService/searchQuery#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskProjects#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectRemove#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskAdd#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskDetail" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/streams#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskDelete#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowBudgetAdopt#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowResume#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskNote#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Coverage" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassAssertIdle#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskList#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/SearchService/searchRead#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStartPass#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactAdd#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Flow" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadStatus#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPause#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactRead#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskList#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLink#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectAdd#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#DatabaseHeader" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactRemove#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUpdate#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskArchive#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassFinish#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ReviewGate" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskShow#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/SearchService/searchRead#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/DecisionService/taskDecisions#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUpdateBulk#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadBegin#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUnlink#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/SearchService/searchQuery#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskContext#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassReserve#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskContext#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowAwait#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassFinish#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLink#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadChunk#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPause#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskArchive#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ActivityService/timeline#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactAdd#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ContextBlocker" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowBudgetAdopt#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskHistory#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactShow#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUpdate#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskRead#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassReserve#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskTarget" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/settings#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskTags#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ArtifactUpdate" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/getVersionInfo#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowAwait#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/DecisionService/taskAnswer#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ArtifactTarget" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStatus#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowBudgetAdopt#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskDelete#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactList#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ContextTask" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadChunk#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadFinish#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/getVersionInfo#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassFinish#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskMove#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#DashboardCounts" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLinks#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadChunk#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Wait" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/getVersionInfo#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Budget" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Artifact" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectList#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/DecisionService/taskDecisions#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUpdate#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#PassReference" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowResume#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassAssertIdle#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskRef" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStartPass#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Continuation" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskCounts" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLog#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStatus#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#BranchCounts" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowClose#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#EventData" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#OpenPass" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Move" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStatus#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactAdd#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/DecisionService/taskAnswer#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ListedLink" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#BudgetReceipt" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ContextPass" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ContextFinding" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#PreviousFlow" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskRead#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStartPass#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskTags#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStart#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowClose#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ActivityService/recap#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskMove#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactRead#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactDelete#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskRead#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ArtifactVersion" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactRead#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskAdd#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ActivityService/recap#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactLink#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskContext#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectRemove#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectResolve#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Highlight" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskSummary" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassAdvance#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactRemove#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskProjects#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ProjectSummary" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskNote" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/streams#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TagCount" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#NotePreview" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskReopen#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskLink" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ArtifactChange" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskShow#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowClose#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactRemove#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/SearchService/searchRead#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectStatus#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#OptionPreview" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/streams#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLinks#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectList#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectResolve#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadBegin#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassAdvance#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectAdd#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLog#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUpdateBulk#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLog#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ContextDecision" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadStatus#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskReopen#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/settings#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPause#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUpdate#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassAdvance#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#PendingDecision" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactList#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TextChange" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLink#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskHistory#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowList#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactDelete#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectStatus#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectStatus#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#LinkPeer" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowAwait#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskPatch" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#SearchHit" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectResolve#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/SearchService/searchQuery#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskReopen#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactLink#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Failure" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#FlowSummary" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUpdate#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStart#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#FailureDetail" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadBegin#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassAssertIdle#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/StatusService/settings#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/DecisionService/taskDecisions#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUnlink#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Author" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactShow#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskHistory#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ActivityService/timeline#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskNote#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskDelete#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskProjects#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUnlink#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#UploadStatusInfo" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ContextFlow" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactDelete#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowList#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowResume#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskList#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ActivityService/timeline#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskShow#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskTags#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ArchiveInfo" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskNote#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Answer" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectRemove#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadFinish#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactShow#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskAdd#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowStart#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowList#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#UnavailableSource" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#ContextEvidence" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectList#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactLink#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactList#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadFinish#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUpdateBulk#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#UnavailableProject" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskStatusHistory" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#AttentionItem" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#MoreAttention" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#DecisionSummary" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ProjectService/projectAdd#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskReceipt" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskUpdate#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/FlowService/flowPassReserve#out" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#TaskStatusChange" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskArchive#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ActivityService/recap#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskLinks#in" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/ArtifactService/artifactUploadStatus#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/DecisionService/taskAnswer#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/TaskService/taskMove#err" => vec![("1.0.0".to_string(), "identical".to_string())],
            "ori.api/:#Event" => vec![("1.0.0".to_string(), "identical".to_string())],
            _ => Vec::new(),
        }
    }
}
fn make_ori_api_v1_0_0_json_codecs() -> Arc<AbstractBaboonJsonCodecsImpl> {
    let mut t = AbstractBaboonJsonCodecsImpl::new();
    t.register("ori.api/SearchService/searchQuery#in", || Arc::new(SearchServiceSearchQueryInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskProjects#in", || Arc::new(TaskServiceTaskProjectsInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectRemove#in", || Arc::new(ProjectServiceProjectRemoveInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskAdd#out", || Arc::new(TaskServiceTaskAddOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskDetail", || Arc::new(TaskDetailV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/streams#out", || Arc::new(StatusServiceStreamsOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskDelete#err", || Arc::new(TaskServiceTaskDeleteErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowBudgetAdopt#in", || Arc::new(FlowServiceFlowBudgetAdoptInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowResume#out", || Arc::new(FlowServiceFlowResumeOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskNote#out", || Arc::new(TaskServiceTaskNoteOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Coverage", || Arc::new(CoverageV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassAssertIdle#err", || Arc::new(FlowServiceFlowPassAssertIdleErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskList#out", || Arc::new(TaskServiceTaskListOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/SearchService/searchRead#out", || Arc::new(SearchServiceSearchReadOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStartPass#out", || Arc::new(FlowServiceFlowStartPassOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactAdd#err", || Arc::new(ArtifactServiceArtifactAddErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Flow", || Arc::new(FlowV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadStatus#out", || Arc::new(ArtifactServiceArtifactUploadStatusOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPause#err", || Arc::new(FlowServiceFlowPauseErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactRead#in", || Arc::new(ArtifactServiceArtifactReadInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskList#in", || Arc::new(TaskServiceTaskListInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLink#err", || Arc::new(TaskServiceTaskLinkErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectAdd#out", || Arc::new(ProjectServiceProjectAddOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#DatabaseHeader", || Arc::new(DatabaseHeaderV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactRemove#in", || Arc::new(ArtifactServiceArtifactRemoveInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUpdate#in", || Arc::new(TaskServiceTaskUpdateInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskArchive#in", || Arc::new(TaskServiceTaskArchiveInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassFinish#in", || Arc::new(FlowServiceFlowPassFinishInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ReviewGate", || Arc::new(ReviewGateV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskShow#in", || Arc::new(TaskServiceTaskShowInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/SearchService/searchRead#err", || Arc::new(SearchServiceSearchReadErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/DecisionService/taskDecisions#out", || Arc::new(DecisionServiceTaskDecisionsOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUpdateBulk#out", || Arc::new(TaskServiceTaskUpdateBulkOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadBegin#out", || Arc::new(ArtifactServiceArtifactUploadBeginOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUnlink#out", || Arc::new(TaskServiceTaskUnlinkOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/SearchService/searchQuery#err", || Arc::new(SearchServiceSearchQueryErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskContext#in", || Arc::new(TaskServiceTaskContextInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassReserve#err", || Arc::new(FlowServiceFlowPassReserveErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskContext#out", || Arc::new(TaskServiceTaskContextOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowAwait#out", || Arc::new(FlowServiceFlowAwaitOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassFinish#out", || Arc::new(FlowServiceFlowPassFinishOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLink#out", || Arc::new(TaskServiceTaskLinkOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadChunk#out", || Arc::new(ArtifactServiceArtifactUploadChunkOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPause#in", || Arc::new(FlowServiceFlowPauseInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskArchive#out", || Arc::new(TaskServiceTaskArchiveOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ActivityService/timeline#err", || Arc::new(ActivityServiceTimelineErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactAdd#in", || Arc::new(ArtifactServiceArtifactAddInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ContextBlocker", || Arc::new(ContextBlockerV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowBudgetAdopt#out", || Arc::new(FlowServiceFlowBudgetAdoptOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskHistory#err", || Arc::new(TaskServiceTaskHistoryErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactShow#err", || Arc::new(ArtifactServiceArtifactShowErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUpdate#out", || Arc::new(TaskServiceTaskUpdateOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskRead#in", || Arc::new(TaskServiceTaskReadInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassReserve#in", || Arc::new(FlowServiceFlowPassReserveInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskTarget", || Arc::new(TaskTargetV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/settings#out", || Arc::new(StatusServiceSettingsOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskTags#out", || Arc::new(TaskServiceTaskTagsOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ArtifactUpdate", || Arc::new(ArtifactUpdateV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/getVersionInfo#err", || Arc::new(StatusServiceGetVersionInfoErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowAwait#in", || Arc::new(FlowServiceFlowAwaitInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/DecisionService/taskAnswer#in", || Arc::new(DecisionServiceTaskAnswerInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ArtifactTarget", || Arc::new(ArtifactTargetV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStatus#out", || Arc::new(FlowServiceFlowStatusOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowBudgetAdopt#err", || Arc::new(FlowServiceFlowBudgetAdoptErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskDelete#in", || Arc::new(TaskServiceTaskDeleteInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactList#err", || Arc::new(ArtifactServiceArtifactListErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ContextTask", || Arc::new(ContextTaskV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadChunk#in", || Arc::new(ArtifactServiceArtifactUploadChunkInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadFinish#err", || Arc::new(ArtifactServiceArtifactUploadFinishErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/getVersionInfo#out", || Arc::new(StatusServiceGetVersionInfoOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassFinish#err", || Arc::new(FlowServiceFlowPassFinishErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskMove#out", || Arc::new(TaskServiceTaskMoveOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#DashboardCounts", || Arc::new(DashboardCountsV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLinks#err", || Arc::new(TaskServiceTaskLinksErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadChunk#err", || Arc::new(ArtifactServiceArtifactUploadChunkErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Wait", || Arc::new(WaitV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/getVersionInfo#in", || Arc::new(StatusServiceGetVersionInfoInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Budget", || Arc::new(BudgetV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Artifact", || Arc::new(ArtifactV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectList#err", || Arc::new(ProjectServiceProjectListErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/DecisionService/taskDecisions#in", || Arc::new(DecisionServiceTaskDecisionsInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUpdate#out", || Arc::new(ArtifactServiceArtifactUpdateOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#PassReference", || Arc::new(PassReferenceV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowResume#err", || Arc::new(FlowServiceFlowResumeErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassAssertIdle#in", || Arc::new(FlowServiceFlowPassAssertIdleInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskRef", || Arc::new(TaskRefV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStartPass#err", || Arc::new(FlowServiceFlowStartPassErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Continuation", || Arc::new(ContinuationV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskCounts", || Arc::new(TaskCountsV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLog#err", || Arc::new(TaskServiceTaskLogErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStatus#err", || Arc::new(FlowServiceFlowStatusErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#BranchCounts", || Arc::new(BranchCountsV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowClose#err", || Arc::new(FlowServiceFlowCloseErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#EventData", || Arc::new(EventDataV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#OpenPass", || Arc::new(OpenPassV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Move", || Arc::new(MoveV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStatus#in", || Arc::new(FlowServiceFlowStatusInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactAdd#out", || Arc::new(ArtifactServiceArtifactAddOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/DecisionService/taskAnswer#out", || Arc::new(DecisionServiceTaskAnswerOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ListedLink", || Arc::new(ListedLinkV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#BudgetReceipt", || Arc::new(BudgetReceiptV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ContextPass", || Arc::new(ContextPassV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ContextFinding", || Arc::new(ContextFindingV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#PreviousFlow", || Arc::new(PreviousFlowV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskRead#err", || Arc::new(TaskServiceTaskReadErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStartPass#in", || Arc::new(FlowServiceFlowStartPassInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskTags#in", || Arc::new(TaskServiceTaskTagsInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStart#err", || Arc::new(FlowServiceFlowStartErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowClose#in", || Arc::new(FlowServiceFlowCloseInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ActivityService/recap#out", || Arc::new(ActivityServiceRecapOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskMove#in", || Arc::new(TaskServiceTaskMoveInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactRead#out", || Arc::new(ArtifactServiceArtifactReadOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactDelete#in", || Arc::new(ArtifactServiceArtifactDeleteInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskRead#out", || Arc::new(TaskServiceTaskReadOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ArtifactVersion", || Arc::new(ArtifactVersionV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactRead#err", || Arc::new(ArtifactServiceArtifactReadErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskAdd#in", || Arc::new(TaskServiceTaskAddInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ActivityService/recap#err", || Arc::new(ActivityServiceRecapErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactLink#in", || Arc::new(ArtifactServiceArtifactLinkInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskContext#err", || Arc::new(TaskServiceTaskContextErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectRemove#err", || Arc::new(ProjectServiceProjectRemoveErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectResolve#out", || Arc::new(ProjectServiceProjectResolveOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Highlight", || Arc::new(HighlightV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskSummary", || Arc::new(TaskSummaryV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassAdvance#out", || Arc::new(FlowServiceFlowPassAdvanceOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactRemove#out", || Arc::new(ArtifactServiceArtifactRemoveOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskProjects#err", || Arc::new(TaskServiceTaskProjectsErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ProjectSummary", || Arc::new(ProjectSummaryV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskNote", || Arc::new(TaskNoteV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/streams#in", || Arc::new(StatusServiceStreamsInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TagCount", || Arc::new(TagCountV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#NotePreview", || Arc::new(NotePreviewV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskReopen#in", || Arc::new(TaskServiceTaskReopenInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskLink", || Arc::new(TaskLinkV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ArtifactChange", || Arc::new(ArtifactChangeV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskShow#out", || Arc::new(TaskServiceTaskShowOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowClose#out", || Arc::new(FlowServiceFlowCloseOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactRemove#err", || Arc::new(ArtifactServiceArtifactRemoveErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/SearchService/searchRead#in", || Arc::new(SearchServiceSearchReadInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectStatus#out", || Arc::new(ProjectServiceProjectStatusOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#OptionPreview", || Arc::new(OptionPreviewV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/streams#err", || Arc::new(StatusServiceStreamsErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLinks#out", || Arc::new(TaskServiceTaskLinksOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectList#out", || Arc::new(ProjectServiceProjectListOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectResolve#in", || Arc::new(ProjectServiceProjectResolveInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadBegin#in", || Arc::new(ArtifactServiceArtifactUploadBeginInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassAdvance#err", || Arc::new(FlowServiceFlowPassAdvanceErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectAdd#err", || Arc::new(ProjectServiceProjectAddErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLog#out", || Arc::new(TaskServiceTaskLogOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUpdateBulk#err", || Arc::new(TaskServiceTaskUpdateBulkErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLog#in", || Arc::new(TaskServiceTaskLogInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ContextDecision", || Arc::new(ContextDecisionV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadStatus#in", || Arc::new(ArtifactServiceArtifactUploadStatusInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskReopen#out", || Arc::new(TaskServiceTaskReopenOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/settings#in", || Arc::new(StatusServiceSettingsInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPause#out", || Arc::new(FlowServiceFlowPauseOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUpdate#in", || Arc::new(ArtifactServiceArtifactUpdateInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassAdvance#in", || Arc::new(FlowServiceFlowPassAdvanceInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#PendingDecision", || Arc::new(PendingDecisionV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactList#out", || Arc::new(ArtifactServiceArtifactListOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TextChange", || Arc::new(TextChangeV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLink#in", || Arc::new(TaskServiceTaskLinkInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskHistory#out", || Arc::new(TaskServiceTaskHistoryOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowList#out", || Arc::new(FlowServiceFlowListOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactDelete#err", || Arc::new(ArtifactServiceArtifactDeleteErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectStatus#err", || Arc::new(ProjectServiceProjectStatusErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectStatus#in", || Arc::new(ProjectServiceProjectStatusInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#LinkPeer", || Arc::new(LinkPeerV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowAwait#err", || Arc::new(FlowServiceFlowAwaitErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskPatch", || Arc::new(TaskPatchV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#SearchHit", || Arc::new(SearchHitV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectResolve#err", || Arc::new(ProjectServiceProjectResolveErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/SearchService/searchQuery#out", || Arc::new(SearchServiceSearchQueryOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskReopen#err", || Arc::new(TaskServiceTaskReopenErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactLink#err", || Arc::new(ArtifactServiceArtifactLinkErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Failure", || Arc::new(FailureV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#FlowSummary", || Arc::new(FlowSummaryV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUpdate#err", || Arc::new(ArtifactServiceArtifactUpdateErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStart#out", || Arc::new(FlowServiceFlowStartOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#FailureDetail", || Arc::new(FailureDetailV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadBegin#err", || Arc::new(ArtifactServiceArtifactUploadBeginErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassAssertIdle#out", || Arc::new(FlowServiceFlowPassAssertIdleOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/StatusService/settings#err", || Arc::new(StatusServiceSettingsErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/DecisionService/taskDecisions#err", || Arc::new(DecisionServiceTaskDecisionsErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUnlink#err", || Arc::new(TaskServiceTaskUnlinkErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Author", || Arc::new(AuthorV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactShow#out", || Arc::new(ArtifactServiceArtifactShowOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskHistory#in", || Arc::new(TaskServiceTaskHistoryInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ActivityService/timeline#out", || Arc::new(ActivityServiceTimelineOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskNote#err", || Arc::new(TaskServiceTaskNoteErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskDelete#out", || Arc::new(TaskServiceTaskDeleteOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskProjects#out", || Arc::new(TaskServiceTaskProjectsOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUnlink#in", || Arc::new(TaskServiceTaskUnlinkInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#UploadStatusInfo", || Arc::new(UploadStatusInfoV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ContextFlow", || Arc::new(ContextFlowV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactDelete#out", || Arc::new(ArtifactServiceArtifactDeleteOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowList#in", || Arc::new(FlowServiceFlowListInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowResume#in", || Arc::new(FlowServiceFlowResumeInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskList#err", || Arc::new(TaskServiceTaskListErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ActivityService/timeline#in", || Arc::new(ActivityServiceTimelineInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskShow#err", || Arc::new(TaskServiceTaskShowErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskTags#err", || Arc::new(TaskServiceTaskTagsErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ArchiveInfo", || Arc::new(ArchiveInfoV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskNote#in", || Arc::new(TaskServiceTaskNoteInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Answer", || Arc::new(AnswerV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectRemove#out", || Arc::new(ProjectServiceProjectRemoveOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadFinish#in", || Arc::new(ArtifactServiceArtifactUploadFinishInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactShow#in", || Arc::new(ArtifactServiceArtifactShowInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskAdd#err", || Arc::new(TaskServiceTaskAddErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowStart#in", || Arc::new(FlowServiceFlowStartInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowList#err", || Arc::new(FlowServiceFlowListErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#UnavailableSource", || Arc::new(UnavailableSourceV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#ContextEvidence", || Arc::new(ContextEvidenceV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectList#in", || Arc::new(ProjectServiceProjectListInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactLink#out", || Arc::new(ArtifactServiceArtifactLinkOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactList#in", || Arc::new(ArtifactServiceArtifactListInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadFinish#out", || Arc::new(ArtifactServiceArtifactUploadFinishOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUpdateBulk#in", || Arc::new(TaskServiceTaskUpdateBulkInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#UnavailableProject", || Arc::new(UnavailableProjectV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskStatusHistory", || Arc::new(TaskStatusHistoryV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#AttentionItem", || Arc::new(AttentionItemV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#MoreAttention", || Arc::new(MoreAttentionV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#DecisionSummary", || Arc::new(DecisionSummaryV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ProjectService/projectAdd#in", || Arc::new(ProjectServiceProjectAddInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskReceipt", || Arc::new(TaskReceiptV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskUpdate#err", || Arc::new(TaskServiceTaskUpdateErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/FlowService/flowPassReserve#out", || Arc::new(FlowServiceFlowPassReserveOutV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#TaskStatusChange", || Arc::new(TaskStatusChangeV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskArchive#err", || Arc::new(TaskServiceTaskArchiveErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ActivityService/recap#in", || Arc::new(ActivityServiceRecapInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskLinks#in", || Arc::new(TaskServiceTaskLinksInV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/ArtifactService/artifactUploadStatus#err", || Arc::new(ArtifactServiceArtifactUploadStatusErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/DecisionService/taskAnswer#err", || Arc::new(DecisionServiceTaskAnswerErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/TaskService/taskMove#err", || Arc::new(TaskServiceTaskMoveErrV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    t.register("ori.api/:#Event", || Arc::new(EventV1_0_0JsonCodec) as Arc<dyn BaboonAnyJsonCodec>);
    Arc::new(t)
}
fn make_ori_api_v1_0_0_bin_codecs() -> Arc<AbstractBaboonUebaCodecsImpl> {
    let mut t = AbstractBaboonUebaCodecsImpl::new();
    t.register("ori.api/SearchService/searchQuery#in", || Arc::new(SearchServiceSearchQueryInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskProjects#in", || Arc::new(TaskServiceTaskProjectsInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectRemove#in", || Arc::new(ProjectServiceProjectRemoveInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskAdd#out", || Arc::new(TaskServiceTaskAddOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskDetail", || Arc::new(TaskDetailV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/streams#out", || Arc::new(StatusServiceStreamsOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskDelete#err", || Arc::new(TaskServiceTaskDeleteErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowBudgetAdopt#in", || Arc::new(FlowServiceFlowBudgetAdoptInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowResume#out", || Arc::new(FlowServiceFlowResumeOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskNote#out", || Arc::new(TaskServiceTaskNoteOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Coverage", || Arc::new(CoverageV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassAssertIdle#err", || Arc::new(FlowServiceFlowPassAssertIdleErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskList#out", || Arc::new(TaskServiceTaskListOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/SearchService/searchRead#out", || Arc::new(SearchServiceSearchReadOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStartPass#out", || Arc::new(FlowServiceFlowStartPassOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactAdd#err", || Arc::new(ArtifactServiceArtifactAddErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Flow", || Arc::new(FlowV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadStatus#out", || Arc::new(ArtifactServiceArtifactUploadStatusOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPause#err", || Arc::new(FlowServiceFlowPauseErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactRead#in", || Arc::new(ArtifactServiceArtifactReadInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskList#in", || Arc::new(TaskServiceTaskListInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLink#err", || Arc::new(TaskServiceTaskLinkErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectAdd#out", || Arc::new(ProjectServiceProjectAddOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#DatabaseHeader", || Arc::new(DatabaseHeaderV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactRemove#in", || Arc::new(ArtifactServiceArtifactRemoveInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUpdate#in", || Arc::new(TaskServiceTaskUpdateInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskArchive#in", || Arc::new(TaskServiceTaskArchiveInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassFinish#in", || Arc::new(FlowServiceFlowPassFinishInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ReviewGate", || Arc::new(ReviewGateV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskShow#in", || Arc::new(TaskServiceTaskShowInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/SearchService/searchRead#err", || Arc::new(SearchServiceSearchReadErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/DecisionService/taskDecisions#out", || Arc::new(DecisionServiceTaskDecisionsOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUpdateBulk#out", || Arc::new(TaskServiceTaskUpdateBulkOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadBegin#out", || Arc::new(ArtifactServiceArtifactUploadBeginOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUnlink#out", || Arc::new(TaskServiceTaskUnlinkOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/SearchService/searchQuery#err", || Arc::new(SearchServiceSearchQueryErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskContext#in", || Arc::new(TaskServiceTaskContextInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassReserve#err", || Arc::new(FlowServiceFlowPassReserveErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskContext#out", || Arc::new(TaskServiceTaskContextOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowAwait#out", || Arc::new(FlowServiceFlowAwaitOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassFinish#out", || Arc::new(FlowServiceFlowPassFinishOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLink#out", || Arc::new(TaskServiceTaskLinkOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadChunk#out", || Arc::new(ArtifactServiceArtifactUploadChunkOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPause#in", || Arc::new(FlowServiceFlowPauseInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskArchive#out", || Arc::new(TaskServiceTaskArchiveOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ActivityService/timeline#err", || Arc::new(ActivityServiceTimelineErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactAdd#in", || Arc::new(ArtifactServiceArtifactAddInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ContextBlocker", || Arc::new(ContextBlockerV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowBudgetAdopt#out", || Arc::new(FlowServiceFlowBudgetAdoptOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskHistory#err", || Arc::new(TaskServiceTaskHistoryErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactShow#err", || Arc::new(ArtifactServiceArtifactShowErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUpdate#out", || Arc::new(TaskServiceTaskUpdateOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskRead#in", || Arc::new(TaskServiceTaskReadInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassReserve#in", || Arc::new(FlowServiceFlowPassReserveInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskTarget", || Arc::new(TaskTargetV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/settings#out", || Arc::new(StatusServiceSettingsOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskTags#out", || Arc::new(TaskServiceTaskTagsOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ArtifactUpdate", || Arc::new(ArtifactUpdateV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/getVersionInfo#err", || Arc::new(StatusServiceGetVersionInfoErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowAwait#in", || Arc::new(FlowServiceFlowAwaitInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/DecisionService/taskAnswer#in", || Arc::new(DecisionServiceTaskAnswerInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ArtifactTarget", || Arc::new(ArtifactTargetV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStatus#out", || Arc::new(FlowServiceFlowStatusOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowBudgetAdopt#err", || Arc::new(FlowServiceFlowBudgetAdoptErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskDelete#in", || Arc::new(TaskServiceTaskDeleteInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactList#err", || Arc::new(ArtifactServiceArtifactListErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ContextTask", || Arc::new(ContextTaskV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadChunk#in", || Arc::new(ArtifactServiceArtifactUploadChunkInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadFinish#err", || Arc::new(ArtifactServiceArtifactUploadFinishErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/getVersionInfo#out", || Arc::new(StatusServiceGetVersionInfoOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassFinish#err", || Arc::new(FlowServiceFlowPassFinishErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskMove#out", || Arc::new(TaskServiceTaskMoveOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#DashboardCounts", || Arc::new(DashboardCountsV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLinks#err", || Arc::new(TaskServiceTaskLinksErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadChunk#err", || Arc::new(ArtifactServiceArtifactUploadChunkErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Wait", || Arc::new(WaitV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/getVersionInfo#in", || Arc::new(StatusServiceGetVersionInfoInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Budget", || Arc::new(BudgetV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Artifact", || Arc::new(ArtifactV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectList#err", || Arc::new(ProjectServiceProjectListErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/DecisionService/taskDecisions#in", || Arc::new(DecisionServiceTaskDecisionsInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUpdate#out", || Arc::new(ArtifactServiceArtifactUpdateOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#PassReference", || Arc::new(PassReferenceV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowResume#err", || Arc::new(FlowServiceFlowResumeErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassAssertIdle#in", || Arc::new(FlowServiceFlowPassAssertIdleInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskRef", || Arc::new(TaskRefV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStartPass#err", || Arc::new(FlowServiceFlowStartPassErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Continuation", || Arc::new(ContinuationV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskCounts", || Arc::new(TaskCountsV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLog#err", || Arc::new(TaskServiceTaskLogErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStatus#err", || Arc::new(FlowServiceFlowStatusErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#BranchCounts", || Arc::new(BranchCountsV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowClose#err", || Arc::new(FlowServiceFlowCloseErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#EventData", || Arc::new(EventDataV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#OpenPass", || Arc::new(OpenPassV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Move", || Arc::new(MoveV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStatus#in", || Arc::new(FlowServiceFlowStatusInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactAdd#out", || Arc::new(ArtifactServiceArtifactAddOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/DecisionService/taskAnswer#out", || Arc::new(DecisionServiceTaskAnswerOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ListedLink", || Arc::new(ListedLinkV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#BudgetReceipt", || Arc::new(BudgetReceiptV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ContextPass", || Arc::new(ContextPassV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ContextFinding", || Arc::new(ContextFindingV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#PreviousFlow", || Arc::new(PreviousFlowV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskRead#err", || Arc::new(TaskServiceTaskReadErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStartPass#in", || Arc::new(FlowServiceFlowStartPassInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskTags#in", || Arc::new(TaskServiceTaskTagsInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStart#err", || Arc::new(FlowServiceFlowStartErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowClose#in", || Arc::new(FlowServiceFlowCloseInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ActivityService/recap#out", || Arc::new(ActivityServiceRecapOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskMove#in", || Arc::new(TaskServiceTaskMoveInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactRead#out", || Arc::new(ArtifactServiceArtifactReadOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactDelete#in", || Arc::new(ArtifactServiceArtifactDeleteInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskRead#out", || Arc::new(TaskServiceTaskReadOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ArtifactVersion", || Arc::new(ArtifactVersionV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactRead#err", || Arc::new(ArtifactServiceArtifactReadErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskAdd#in", || Arc::new(TaskServiceTaskAddInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ActivityService/recap#err", || Arc::new(ActivityServiceRecapErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactLink#in", || Arc::new(ArtifactServiceArtifactLinkInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskContext#err", || Arc::new(TaskServiceTaskContextErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectRemove#err", || Arc::new(ProjectServiceProjectRemoveErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectResolve#out", || Arc::new(ProjectServiceProjectResolveOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Highlight", || Arc::new(HighlightV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskSummary", || Arc::new(TaskSummaryV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassAdvance#out", || Arc::new(FlowServiceFlowPassAdvanceOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactRemove#out", || Arc::new(ArtifactServiceArtifactRemoveOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskProjects#err", || Arc::new(TaskServiceTaskProjectsErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ProjectSummary", || Arc::new(ProjectSummaryV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskNote", || Arc::new(TaskNoteV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/streams#in", || Arc::new(StatusServiceStreamsInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TagCount", || Arc::new(TagCountV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#NotePreview", || Arc::new(NotePreviewV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskReopen#in", || Arc::new(TaskServiceTaskReopenInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskLink", || Arc::new(TaskLinkV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ArtifactChange", || Arc::new(ArtifactChangeV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskShow#out", || Arc::new(TaskServiceTaskShowOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowClose#out", || Arc::new(FlowServiceFlowCloseOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactRemove#err", || Arc::new(ArtifactServiceArtifactRemoveErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/SearchService/searchRead#in", || Arc::new(SearchServiceSearchReadInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectStatus#out", || Arc::new(ProjectServiceProjectStatusOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#OptionPreview", || Arc::new(OptionPreviewV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/streams#err", || Arc::new(StatusServiceStreamsErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLinks#out", || Arc::new(TaskServiceTaskLinksOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectList#out", || Arc::new(ProjectServiceProjectListOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectResolve#in", || Arc::new(ProjectServiceProjectResolveInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadBegin#in", || Arc::new(ArtifactServiceArtifactUploadBeginInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassAdvance#err", || Arc::new(FlowServiceFlowPassAdvanceErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectAdd#err", || Arc::new(ProjectServiceProjectAddErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLog#out", || Arc::new(TaskServiceTaskLogOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUpdateBulk#err", || Arc::new(TaskServiceTaskUpdateBulkErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLog#in", || Arc::new(TaskServiceTaskLogInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ContextDecision", || Arc::new(ContextDecisionV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadStatus#in", || Arc::new(ArtifactServiceArtifactUploadStatusInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskReopen#out", || Arc::new(TaskServiceTaskReopenOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/settings#in", || Arc::new(StatusServiceSettingsInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPause#out", || Arc::new(FlowServiceFlowPauseOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUpdate#in", || Arc::new(ArtifactServiceArtifactUpdateInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassAdvance#in", || Arc::new(FlowServiceFlowPassAdvanceInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#PendingDecision", || Arc::new(PendingDecisionV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactList#out", || Arc::new(ArtifactServiceArtifactListOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TextChange", || Arc::new(TextChangeV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLink#in", || Arc::new(TaskServiceTaskLinkInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskHistory#out", || Arc::new(TaskServiceTaskHistoryOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowList#out", || Arc::new(FlowServiceFlowListOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactDelete#err", || Arc::new(ArtifactServiceArtifactDeleteErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectStatus#err", || Arc::new(ProjectServiceProjectStatusErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectStatus#in", || Arc::new(ProjectServiceProjectStatusInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#LinkPeer", || Arc::new(LinkPeerV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowAwait#err", || Arc::new(FlowServiceFlowAwaitErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskPatch", || Arc::new(TaskPatchV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#SearchHit", || Arc::new(SearchHitV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectResolve#err", || Arc::new(ProjectServiceProjectResolveErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/SearchService/searchQuery#out", || Arc::new(SearchServiceSearchQueryOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskReopen#err", || Arc::new(TaskServiceTaskReopenErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactLink#err", || Arc::new(ArtifactServiceArtifactLinkErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Failure", || Arc::new(FailureV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#FlowSummary", || Arc::new(FlowSummaryV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUpdate#err", || Arc::new(ArtifactServiceArtifactUpdateErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStart#out", || Arc::new(FlowServiceFlowStartOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#FailureDetail", || Arc::new(FailureDetailV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadBegin#err", || Arc::new(ArtifactServiceArtifactUploadBeginErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassAssertIdle#out", || Arc::new(FlowServiceFlowPassAssertIdleOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/StatusService/settings#err", || Arc::new(StatusServiceSettingsErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/DecisionService/taskDecisions#err", || Arc::new(DecisionServiceTaskDecisionsErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUnlink#err", || Arc::new(TaskServiceTaskUnlinkErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Author", || Arc::new(AuthorV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactShow#out", || Arc::new(ArtifactServiceArtifactShowOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskHistory#in", || Arc::new(TaskServiceTaskHistoryInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ActivityService/timeline#out", || Arc::new(ActivityServiceTimelineOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskNote#err", || Arc::new(TaskServiceTaskNoteErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskDelete#out", || Arc::new(TaskServiceTaskDeleteOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskProjects#out", || Arc::new(TaskServiceTaskProjectsOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUnlink#in", || Arc::new(TaskServiceTaskUnlinkInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#UploadStatusInfo", || Arc::new(UploadStatusInfoV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ContextFlow", || Arc::new(ContextFlowV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactDelete#out", || Arc::new(ArtifactServiceArtifactDeleteOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowList#in", || Arc::new(FlowServiceFlowListInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowResume#in", || Arc::new(FlowServiceFlowResumeInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskList#err", || Arc::new(TaskServiceTaskListErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ActivityService/timeline#in", || Arc::new(ActivityServiceTimelineInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskShow#err", || Arc::new(TaskServiceTaskShowErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskTags#err", || Arc::new(TaskServiceTaskTagsErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ArchiveInfo", || Arc::new(ArchiveInfoV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskNote#in", || Arc::new(TaskServiceTaskNoteInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Answer", || Arc::new(AnswerV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectRemove#out", || Arc::new(ProjectServiceProjectRemoveOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadFinish#in", || Arc::new(ArtifactServiceArtifactUploadFinishInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactShow#in", || Arc::new(ArtifactServiceArtifactShowInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskAdd#err", || Arc::new(TaskServiceTaskAddErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowStart#in", || Arc::new(FlowServiceFlowStartInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowList#err", || Arc::new(FlowServiceFlowListErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#UnavailableSource", || Arc::new(UnavailableSourceV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#ContextEvidence", || Arc::new(ContextEvidenceV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectList#in", || Arc::new(ProjectServiceProjectListInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactLink#out", || Arc::new(ArtifactServiceArtifactLinkOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactList#in", || Arc::new(ArtifactServiceArtifactListInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadFinish#out", || Arc::new(ArtifactServiceArtifactUploadFinishOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUpdateBulk#in", || Arc::new(TaskServiceTaskUpdateBulkInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#UnavailableProject", || Arc::new(UnavailableProjectV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskStatusHistory", || Arc::new(TaskStatusHistoryV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#AttentionItem", || Arc::new(AttentionItemV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#MoreAttention", || Arc::new(MoreAttentionV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#DecisionSummary", || Arc::new(DecisionSummaryV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ProjectService/projectAdd#in", || Arc::new(ProjectServiceProjectAddInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskReceipt", || Arc::new(TaskReceiptV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskUpdate#err", || Arc::new(TaskServiceTaskUpdateErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/FlowService/flowPassReserve#out", || Arc::new(FlowServiceFlowPassReserveOutV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#TaskStatusChange", || Arc::new(TaskStatusChangeV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskArchive#err", || Arc::new(TaskServiceTaskArchiveErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ActivityService/recap#in", || Arc::new(ActivityServiceRecapInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskLinks#in", || Arc::new(TaskServiceTaskLinksInV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/ArtifactService/artifactUploadStatus#err", || Arc::new(ArtifactServiceArtifactUploadStatusErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/DecisionService/taskAnswer#err", || Arc::new(DecisionServiceTaskAnswerErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/TaskService/taskMove#err", || Arc::new(TaskServiceTaskMoveErrV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    t.register("ori.api/:#Event", || Arc::new(EventV1_0_0BinCodec) as Arc<dyn BaboonAnyBinCodec>);
    Arc::new(t)
}

pub struct DomainOriApiFacade {
    pub facade: BaboonCodecsFacade,
}

impl DomainOriApiFacade {
    pub fn new() -> Self {
        let facade = BaboonCodecsFacade::new();
        facade.register_with_meta(
            BaboonDomainVersion::new("ori.api", "1.0.0"),
            make_ori_api_v1_0_0_json_codecs,
            make_ori_api_v1_0_0_bin_codecs,
            || Arc::new(DomainOriApiV1_0_0Meta) as Arc<dyn BaboonAnyMeta>,
        );
        DomainOriApiFacade { facade }
    }
}

impl Default for DomainOriApiFacade {
    fn default() -> Self { Self::new() }
}