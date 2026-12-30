use crate::{
    error::OriError,
    operations::{self, Effect, Handler, OPERATIONS, Operation, Output},
    store::Store,
};
use rmcp::{ErrorData, RoleServer, ServerHandler, model::*, service::RequestContext};
use serde_json::json;

#[derive(Clone)]
pub struct Server {
    store: Store,
}
impl Server {
    pub fn new(store: Store) -> Self {
        Self { store }
    }
}

fn tool(op: &Operation) -> Tool {
    let read = op.effect == Effect::Read;
    let output = operations::into_arguments(op.result.schema(op.name));
    Tool::new(op.name, op.description, op.input_schema())
        .with_annotations(
            ToolAnnotations::new()
                .read_only(read)
                .destructive(op.potentially_destructive())
                .idempotent(read || op.handler == Handler::Register)
                .open_world(false),
        )
        .with_title(op.cli())
        .with_raw_output_schema(output.into())
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions("Use project_list to find projects or project_add to register one.\nUse an absolute path inside a registered project, or all=true for workspace reads. Use the exact project root for project_add, project_remove and task_move.to_project.\nTo start or resume work or after a context compaction, call recap first; use project_status for attention lists and timeline for the latest events.\nUse task_list or search_query to find work.\nUse task_context for a task and its flow, open work and recent evidence. Read task_show before editing. Guard writes with if_revision; flow_start_pass and flow_pass_advance take independent if_flow_revision, if_budget_revision and if_task_revision guards.\nAlways pass author as agent with session when acting as an agent.\nUse owner only for an action by the owner.\nA numeric decision answer selects a one-based option; a string records literal text.\nFollow next_cursor using the same filters; task_read opens pinned fields and events.\nUse search_read with a hit token to read the source.")
    }
    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(
            OPERATIONS.iter().map(tool).collect(),
        ))
    }
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let Ok(op) = operations::lookup(&request.name) else {
            return Ok(
                CallToolResult::structured_error(json!(OriError::unknown(&request.name))).into(),
            );
        };
        let value = match self
            .store
            .call_operation(op, request.arguments.unwrap_or_default())
            .await
        {
            Ok(value) => value,
            Err(error) => return Ok(CallToolResult::structured_error(json!(error)).into()),
        };
        let result = if matches!(
            op.result,
            Output::Events
                | Output::Dashboard
                | Output::Timeline
                | Output::Updated
                | Output::Deletion
        ) {
            let mut bytes = Vec::new();
            if matches!(op.result, Output::Timeline) {
                crate::human::render_timeline(&mut bytes, &value, true)
            } else {
                crate::human::render(&mut bytes, &value, op, None)
            }
            .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
            let summary = String::from_utf8(bytes).expect("human renderer writes UTF-8 text");
            let mut result = CallToolResult::success(vec![ContentBlock::text(summary)]);
            result.structured_content = Some(value);
            result
        } else {
            CallToolResult::structured(value)
        };
        Ok(result.into())
    }
}
