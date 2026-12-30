use crate::baboon_runtime::BaboonBinDecode;
use crate::baboon_runtime::BaboonBinEncode;
use crate::baboon_runtime::BaboonCodecContext;
use crate::baboon_service_wiring::BaboonMethodId;
use crate::baboon_service_wiring::IBaboonJsonService;
use crate::baboon_service_wiring::IBaboonUebaService;
use crate::ori::api::baboon_service_rt::IBaboonServiceRt;
use crate::ori::api::task_service::TaskService;

pub async fn invoke_json_task_service<Rt: IBaboonServiceRt>(
    method: &BaboonMethodId,
    data: &str,
    impl_: &(impl crate::ori::api::task_service::TaskService + Send + Sync),
    rt: &Rt,
    _ctx: &BaboonCodecContext,
) -> Result<String, crate::baboon_service_wiring::BaboonWiringError> {
    match method.method_name.as_str() {
        "taskAdd" => {
            let input: Result<crate::ori::api::taskservice::taskadd::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskadd::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_add(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskShow" => {
            let input: Result<crate::ori::api::taskservice::taskshow::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskshow::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_show(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskContext" => {
            let input: Result<crate::ori::api::taskservice::taskcontext::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskcontext::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_context(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskList" => {
            let input: Result<crate::ori::api::taskservice::tasklist::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::tasklist::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_list(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskProjects" => {
            let input: Result<crate::ori::api::taskservice::taskprojects::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskprojects::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_projects(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskTags" => {
            let input: Result<crate::ori::api::taskservice::tasktags::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::tasktags::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_tags(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskUpdate" => {
            let input: Result<crate::ori::api::taskservice::taskupdate::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskupdate::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_update(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskUpdateBulk" => {
            let input: Result<crate::ori::api::taskservice::taskupdatebulk::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskupdatebulk::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_update_bulk(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskDelete" => {
            let input: Result<crate::ori::api::taskservice::taskdelete::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskdelete::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_delete(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskNote" => {
            let input: Result<crate::ori::api::taskservice::tasknote::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::tasknote::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_note(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskLog" => {
            let input: Result<crate::ori::api::taskservice::tasklog::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::tasklog::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_log(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskHistory" => {
            let input: Result<crate::ori::api::taskservice::taskhistory::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskhistory::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_history(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskMove" => {
            let input: Result<crate::ori::api::taskservice::taskmove::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskmove::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_move(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskArchive" => {
            let input: Result<crate::ori::api::taskservice::taskarchive::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskarchive::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_archive(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskReopen" => {
            let input: Result<crate::ori::api::taskservice::taskreopen::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskreopen::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_reopen(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskLink" => {
            let input: Result<crate::ori::api::taskservice::tasklink::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::tasklink::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_link(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskUnlink" => {
            let input: Result<crate::ori::api::taskservice::taskunlink::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskunlink::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_unlink(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskLinks" => {
            let input: Result<crate::ori::api::taskservice::tasklinks::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::tasklinks::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_links(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskRead" => {
            let input: Result<crate::ori::api::taskservice::taskread::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::taskservice::taskread::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_read(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        _ => rt.fail(crate::baboon_service_wiring::BaboonWiringError::NoMatchingMethod(method.clone())),
    }
}

pub async fn invoke_ueba_task_service<Rt: IBaboonServiceRt>(
    method: &BaboonMethodId,
    data: &[u8],
    impl_: &(impl crate::ori::api::task_service::TaskService + Send + Sync),
    rt: &Rt,
    ctx: &BaboonCodecContext,
) -> Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError> {
    match method.method_name.as_str() {
        "taskAdd" => {
            let input: Result<crate::ori::api::taskservice::taskadd::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_add(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskShow" => {
            let input: Result<crate::ori::api::taskservice::taskshow::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_show(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskContext" => {
            let input: Result<crate::ori::api::taskservice::taskcontext::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_context(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskList" => {
            let input: Result<crate::ori::api::taskservice::tasklist::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_list(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskProjects" => {
            let input: Result<crate::ori::api::taskservice::taskprojects::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_projects(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskTags" => {
            let input: Result<crate::ori::api::taskservice::tasktags::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_tags(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskUpdate" => {
            let input: Result<crate::ori::api::taskservice::taskupdate::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_update(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskUpdateBulk" => {
            let input: Result<crate::ori::api::taskservice::taskupdatebulk::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_update_bulk(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskDelete" => {
            let input: Result<crate::ori::api::taskservice::taskdelete::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_delete(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskNote" => {
            let input: Result<crate::ori::api::taskservice::tasknote::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_note(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskLog" => {
            let input: Result<crate::ori::api::taskservice::tasklog::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_log(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskHistory" => {
            let input: Result<crate::ori::api::taskservice::taskhistory::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_history(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskMove" => {
            let input: Result<crate::ori::api::taskservice::taskmove::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_move(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskArchive" => {
            let input: Result<crate::ori::api::taskservice::taskarchive::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_archive(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskReopen" => {
            let input: Result<crate::ori::api::taskservice::taskreopen::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_reopen(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskLink" => {
            let input: Result<crate::ori::api::taskservice::tasklink::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_link(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskUnlink" => {
            let input: Result<crate::ori::api::taskservice::taskunlink::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_unlink(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskLinks" => {
            let input: Result<crate::ori::api::taskservice::tasklinks::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_links(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "taskRead" => {
            let input: Result<crate::ori::api::taskservice::taskread::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.task_read(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                let mut out_buf = Vec::new();
                match BaboonBinEncode::encode_ueba(&v, ctx, &mut out_buf) {
                    Ok(()) => rt.pure(out_buf),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        _ => rt.fail(crate::baboon_service_wiring::BaboonWiringError::NoMatchingMethod(method.clone())),
    }
}

pub struct TaskServiceJsonService<Impl, Rt>
where
Impl: TaskService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    impl_: Impl,
    rt: Rt,
}

impl<Impl, Rt> TaskServiceJsonService<Impl, Rt>
where
Impl: TaskService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    pub fn new(impl_: Impl, rt: Rt) -> Self {
        Self { impl_, rt, }
    }
}

impl<Impl, Rt> IBaboonJsonService<std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, crate::baboon_service_wiring::BaboonWiringError>>>>> for TaskServiceJsonService<Impl, Rt>
where
Impl: TaskService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    fn service_name(&self) -> &str { "TaskService" }
    fn invoke(&self, method: &BaboonMethodId, data: &str, ctx: &BaboonCodecContext) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, crate::baboon_service_wiring::BaboonWiringError>>>> {
        let method_owned = method.clone();
        let impl_clone = self.impl_.clone();
        let rt_clone = self.rt.clone();
        let data_owned: String = data.to_string();
        let codec_ctx = ctx.clone();
        Box::pin(async move {
            invoke_json_task_service(&method_owned, data_owned.as_str(), &impl_clone, &rt_clone, &codec_ctx).await
        })
    }
}

pub struct TaskServiceUebaService<Impl, Rt>
where
Impl: TaskService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    impl_: Impl,
    rt: Rt,
}

impl<Impl, Rt> TaskServiceUebaService<Impl, Rt>
where
Impl: TaskService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    pub fn new(impl_: Impl, rt: Rt) -> Self {
        Self { impl_, rt, }
    }
}

impl<Impl, Rt> IBaboonUebaService<std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError>>>>> for TaskServiceUebaService<Impl, Rt>
where
Impl: TaskService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    fn service_name(&self) -> &str { "TaskService" }
    fn invoke(&self, method: &BaboonMethodId, data: &[u8], ctx: &BaboonCodecContext) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError>>>> {
        let method_owned = method.clone();
        let impl_clone = self.impl_.clone();
        let rt_clone = self.rt.clone();
        let data_owned: Vec<u8> = data.to_vec();
        let codec_ctx = ctx.clone();
        Box::pin(async move {
            invoke_ueba_task_service(&method_owned, data_owned.as_slice(), &impl_clone, &rt_clone, &codec_ctx).await
        })
    }
}