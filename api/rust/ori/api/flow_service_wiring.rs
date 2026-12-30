use crate::baboon_runtime::BaboonBinDecode;
use crate::baboon_runtime::BaboonBinEncode;
use crate::baboon_runtime::BaboonCodecContext;
use crate::baboon_service_wiring::BaboonMethodId;
use crate::baboon_service_wiring::IBaboonJsonService;
use crate::baboon_service_wiring::IBaboonUebaService;
use crate::ori::api::baboon_service_rt::IBaboonServiceRt;
use crate::ori::api::flow_service::FlowService;

pub async fn invoke_json_flow_service<Rt: IBaboonServiceRt>(
    method: &BaboonMethodId,
    data: &str,
    impl_: &(impl crate::ori::api::flow_service::FlowService + Send + Sync),
    rt: &Rt,
    _ctx: &BaboonCodecContext,
) -> Result<String, crate::baboon_service_wiring::BaboonWiringError> {
    match method.method_name.as_str() {
        "flowList" => {
            let input: Result<crate::ori::api::flowservice::flowlist::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowlist::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_list(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowStatus" => {
            let input: Result<crate::ori::api::flowservice::flowstatus::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowstatus::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_status(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowStart" => {
            let input: Result<crate::ori::api::flowservice::flowstart::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowstart::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_start(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowStartPass" => {
            let input: Result<crate::ori::api::flowservice::flowstartpass::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowstartpass::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_start_pass(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowPause" => {
            let input: Result<crate::ori::api::flowservice::flowpause::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowpause::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pause(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowAwait" => {
            let input: Result<crate::ori::api::flowservice::flowawait::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowawait::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_await(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowResume" => {
            let input: Result<crate::ori::api::flowservice::flowresume::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowresume::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_resume(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowClose" => {
            let input: Result<crate::ori::api::flowservice::flowclose::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowclose::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_close(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowBudgetAdopt" => {
            let input: Result<crate::ori::api::flowservice::flowbudgetadopt::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowbudgetadopt::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_budget_adopt(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowPassReserve" => {
            let input: Result<crate::ori::api::flowservice::flowpassreserve::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowpassreserve::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pass_reserve(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowPassFinish" => {
            let input: Result<crate::ori::api::flowservice::flowpassfinish::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowpassfinish::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pass_finish(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowPassAdvance" => {
            let input: Result<crate::ori::api::flowservice::flowpassadvance::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowpassadvance::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pass_advance(v).await;
                rt.left_map(call_result, |err| async move { crate::baboon_service_wiring::BaboonWiringError::CallFailed(method.clone(), Box::new(err)) }).await
            }).await;
            rt.flat_map(output, |v| async move {
                match v.encode_json(&crate::baboon_runtime::BaboonCodecContext::Compact).map(|j| j.to_string()) {
                    Ok(s) => rt.pure(s),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::EncoderFailed(method.clone(), Box::new(e))),
                }
            }).await
        }
        "flowPassAssertIdle" => {
            let input: Result<crate::ori::api::flowservice::flowpassassertidle::input::In, crate::baboon_service_wiring::BaboonWiringError> = match serde_json::from_str::<serde_json::Value>(data)
                .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)
                .and_then(|parsed| <crate::ori::api::flowservice::flowpassassertidle::input::In>::decode_json(&crate::baboon_runtime::BaboonCodecContext::Compact, &parsed).map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>)) {
                Ok(v) => rt.pure(v),
                Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pass_assert_idle(v).await;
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

pub async fn invoke_ueba_flow_service<Rt: IBaboonServiceRt>(
    method: &BaboonMethodId,
    data: &[u8],
    impl_: &(impl crate::ori::api::flow_service::FlowService + Send + Sync),
    rt: &Rt,
    ctx: &BaboonCodecContext,
) -> Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError> {
    match method.method_name.as_str() {
        "flowList" => {
            let input: Result<crate::ori::api::flowservice::flowlist::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_list(v).await;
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
        "flowStatus" => {
            let input: Result<crate::ori::api::flowservice::flowstatus::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_status(v).await;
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
        "flowStart" => {
            let input: Result<crate::ori::api::flowservice::flowstart::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_start(v).await;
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
        "flowStartPass" => {
            let input: Result<crate::ori::api::flowservice::flowstartpass::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_start_pass(v).await;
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
        "flowPause" => {
            let input: Result<crate::ori::api::flowservice::flowpause::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pause(v).await;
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
        "flowAwait" => {
            let input: Result<crate::ori::api::flowservice::flowawait::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_await(v).await;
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
        "flowResume" => {
            let input: Result<crate::ori::api::flowservice::flowresume::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_resume(v).await;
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
        "flowClose" => {
            let input: Result<crate::ori::api::flowservice::flowclose::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_close(v).await;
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
        "flowBudgetAdopt" => {
            let input: Result<crate::ori::api::flowservice::flowbudgetadopt::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_budget_adopt(v).await;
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
        "flowPassReserve" => {
            let input: Result<crate::ori::api::flowservice::flowpassreserve::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pass_reserve(v).await;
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
        "flowPassFinish" => {
            let input: Result<crate::ori::api::flowservice::flowpassfinish::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pass_finish(v).await;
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
        "flowPassAdvance" => {
            let input: Result<crate::ori::api::flowservice::flowpassadvance::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pass_advance(v).await;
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
        "flowPassAssertIdle" => {
            let input: Result<crate::ori::api::flowservice::flowpassassertidle::input::In, crate::baboon_service_wiring::BaboonWiringError> = {
                let mut cursor = std::io::Cursor::new(data);
                match BaboonBinDecode::decode_ueba(ctx, &mut cursor) {
                    Ok(v) => rt.pure(v),
                    Err(e) => rt.fail(crate::baboon_service_wiring::BaboonWiringError::DecoderFailed(method.clone(), e)),
                }
            };
            let output = rt.flat_map(input, |v| async move {
                let call_result = impl_.flow_pass_assert_idle(v).await;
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

pub struct FlowServiceJsonService<Impl, Rt>
where
Impl: FlowService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    impl_: Impl,
    rt: Rt,
}

impl<Impl, Rt> FlowServiceJsonService<Impl, Rt>
where
Impl: FlowService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    pub fn new(impl_: Impl, rt: Rt) -> Self {
        Self { impl_, rt, }
    }
}

impl<Impl, Rt> IBaboonJsonService<std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, crate::baboon_service_wiring::BaboonWiringError>>>>> for FlowServiceJsonService<Impl, Rt>
where
Impl: FlowService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    fn service_name(&self) -> &str { "FlowService" }
    fn invoke(&self, method: &BaboonMethodId, data: &str, ctx: &BaboonCodecContext) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<String, crate::baboon_service_wiring::BaboonWiringError>>>> {
        let method_owned = method.clone();
        let impl_clone = self.impl_.clone();
        let rt_clone = self.rt.clone();
        let data_owned: String = data.to_string();
        let codec_ctx = ctx.clone();
        Box::pin(async move {
            invoke_json_flow_service(&method_owned, data_owned.as_str(), &impl_clone, &rt_clone, &codec_ctx).await
        })
    }
}

pub struct FlowServiceUebaService<Impl, Rt>
where
Impl: FlowService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    impl_: Impl,
    rt: Rt,
}

impl<Impl, Rt> FlowServiceUebaService<Impl, Rt>
where
Impl: FlowService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    pub fn new(impl_: Impl, rt: Rt) -> Self {
        Self { impl_, rt, }
    }
}

impl<Impl, Rt> IBaboonUebaService<std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError>>>>> for FlowServiceUebaService<Impl, Rt>
where
Impl: FlowService + Clone + Send + Sync + 'static,
    Rt: IBaboonServiceRt + Clone + Send + Sync + 'static,
{
    fn service_name(&self) -> &str { "FlowService" }
    fn invoke(&self, method: &BaboonMethodId, data: &[u8], ctx: &BaboonCodecContext) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<Vec<u8>, crate::baboon_service_wiring::BaboonWiringError>>>> {
        let method_owned = method.clone();
        let impl_clone = self.impl_.clone();
        let rt_clone = self.rt.clone();
        let data_owned: Vec<u8> = data.to_vec();
        let codec_ctx = ctx.clone();
        Box::pin(async move {
            invoke_ueba_flow_service(&method_owned, data_owned.as_slice(), &impl_clone, &rt_clone, &codec_ctx).await
        })
    }
}