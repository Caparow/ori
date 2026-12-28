use crate::baboon_runtime::BaboonBinDecode;
use crate::baboon_runtime::BaboonBinEncode;
use crate::baboon_runtime::BaboonCodecContext;
use crate::baboon_service_wiring::BaboonMethodId;
use crate::baboon_service_wiring::IBaboonJsonService;
use crate::baboon_service_wiring::IBaboonUebaService;
use crate::ori::api::artifact_service::ArtifactService;
use crate::ori::api::baboon_service_rt::IBaboonServiceRt;

pub async fn invoke_json_artifact_service<Rt: IBaboonServiceRt>(
    method: &BaboonMethodId,
    data: &str,
    impl_: &(impl crate::ori::api::artifact_service::ArtifactService + Send + Sync),
    rt: &Rt,
    _ctx: &BaboonCodecContext,
) -> Result<String, crate::baboon_service_wiring::BaboonWiringError> {
    match method.method_name.as_str() {
        "artifactAdd" => {
            let input: Result<crate::ori::api::artifactservice::artifactadd::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactadd::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_add(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactUploadBegin" => {
            let input: Result<crate::ori::api::artifactservice::artifactuploadbegin::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactuploadbegin::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_upload_begin(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactUploadChunk" => {
            let input: Result<crate::ori::api::artifactservice::artifactuploadchunk::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactuploadchunk::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_upload_chunk(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactUploadStatus" => {
            let input: Result<crate::ori::api::artifactservice::artifactuploadstatus::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactuploadstatus::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_upload_status(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactUploadFinish" => {
            let input: Result<crate::ori::api::artifactservice::artifactuploadfinish::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactuploadfinish::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_upload_finish(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactLink" => {
            let input: Result<crate::ori::api::artifactservice::artifactlink::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactlink::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_link(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactUpdate" => {
            let input: Result<crate::ori::api::artifactservice::artifactupdate::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactupdate::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_update(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactList" => {
            let input: Result<crate::ori::api::artifactservice::artifactlist::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactlist::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_list(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactShow" => {
            let input: Result<crate::ori::api::artifactservice::artifactshow::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactshow::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_show(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactRead" => {
            let input: Result<crate::ori::api::artifactservice::artifactread::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactread::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_read(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactDelete" => {
            let input: Result<crate::ori::api::artifactservice::artifactdelete::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactdelete::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_delete(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "artifactRemove" => {
            let input: Result<crate::ori::api::artifactservice::artifactremove::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::artifactservice::artifactremove::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_remove(v).await;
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

pub async fn invoke_ueba_artifact_service<Rt: IBaboonServiceRt>(
    method: &BaboonMethodId,
    data: &[u8],
    impl_: &(impl crate::ori::api::artifact_service::ArtifactService + Send + Sync),
    rt: &Rt,
    ctx: &BaboonCodecContext,
) -> Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError> {
    match method.method_name.as_str() {
        "artifactAdd" => {
            let input: Result<crate::ori::api::artifactservice::artifactadd::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_add(v).await;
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
        "artifactUploadBegin" => {
            let input: Result<crate::ori::api::artifactservice::artifactuploadbegin::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_upload_begin(v).await;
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
        "artifactUploadChunk" => {
            let input: Result<crate::ori::api::artifactservice::artifactuploadchunk::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_upload_chunk(v).await;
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
        "artifactUploadStatus" => {
            let input: Result<crate::ori::api::artifactservice::artifactuploadstatus::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_upload_status(v).await;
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
        "artifactUploadFinish" => {
            let input: Result<crate::ori::api::artifactservice::artifactuploadfinish::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_upload_finish(v).await;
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
        "artifactLink" => {
            let input: Result<crate::ori::api::artifactservice::artifactlink::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_link(v).await;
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
        "artifactUpdate" => {
            let input: Result<crate::ori::api::artifactservice::artifactupdate::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_update(v).await;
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
        "artifactList" => {
            let input: Result<crate::ori::api::artifactservice::artifactlist::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_list(v).await;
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
        "artifactShow" => {
            let input: Result<crate::ori::api::artifactservice::artifactshow::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_show(v).await;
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
        "artifactRead" => {
            let input: Result<crate::ori::api::artifactservice::artifactread::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_read(v).await;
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
        "artifactDelete" => {
            let input: Result<crate::ori::api::artifactservice::artifactdelete::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_delete(v).await;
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
        "artifactRemove" => {
            let input: Result<crate::ori::api::artifactservice::artifactremove::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.artifact_remove(v).await;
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

pub struct ArtifactServiceJsonService<Impl, Rt>
where
Impl: ArtifactService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    impl_: Impl,
    rt: Rt,
}

impl<Impl, Rt> ArtifactServiceJsonService<Impl, Rt>
where
Impl: ArtifactService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    pub fn new(impl_: Impl, rt: Rt) -> Self {
        Self { impl_, rt, }
    }
}

impl<Impl, Rt> IBaboonJsonService<std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, crate::baboon_service_wiring::BaboonWiringError>>>>> for ArtifactServiceJsonService<Impl, Rt>
where
Impl: ArtifactService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    fn service_name(&self) -> &str { "ArtifactService" }
    fn invoke(&self, method: &BaboonMethodId, data: &str, ctx: &BaboonCodecContext) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, crate::baboon_service_wiring::BaboonWiringError>>>> {
        let method_owned = method.clone();
        let impl_clone = self.impl_.clone();
        let rt_clone = self.rt.clone();
        let data_owned: String = data.to_string();
        let codec_ctx = ctx.clone();
        Box::pin(async move {
            invoke_json_artifact_service(&method_owned, data_owned.as_str(), &impl_clone, &rt_clone, &codec_ctx).await
        })
    }
}

pub struct ArtifactServiceUebaService<Impl, Rt>
where
Impl: ArtifactService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    impl_: Impl,
    rt: Rt,
}

impl<Impl, Rt> ArtifactServiceUebaService<Impl, Rt>
where
Impl: ArtifactService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    pub fn new(impl_: Impl, rt: Rt) -> Self {
        Self { impl_, rt, }
    }
}

impl<Impl, Rt> IBaboonUebaService<std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError>>>>> for ArtifactServiceUebaService<Impl, Rt>
where
Impl: ArtifactService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    fn service_name(&self) -> &str { "ArtifactService" }
    fn invoke(&self, method: &BaboonMethodId, data: &[u8], ctx: &BaboonCodecContext) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError>>>> {
        let method_owned = method.clone();
        let impl_clone = self.impl_.clone();
        let rt_clone = self.rt.clone();
        let data_owned: Vec<u8> = data.to_vec();
        let codec_ctx = ctx.clone();
        Box::pin(async move {
            invoke_ueba_artifact_service(&method_owned, data_owned.as_slice(), &impl_clone, &rt_clone, &codec_ctx).await
        })
    }
}