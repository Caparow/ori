pub(crate) const DEFAULT_PORT: u16 = 7319;
pub(crate) const EVENTS: &str = "/admin/api/events";
pub(crate) const IMPORT: &str = "/cli/project/import";
pub(crate) const UPLOAD: &str = "/admin/api/artifacts/upload";
pub(crate) const DOWNLOAD: &str = "/admin/api/artifacts/download";
pub(crate) const EXPORT: &str = "/admin/api/tasks/export";
pub(crate) const MCP: &str = "/mcp";
pub(crate) const WS: &str = "/api/ws";

pub(crate) fn address(port: u16) -> String {
    format!("127.0.0.1:{port}")
}

pub(crate) fn origin(port: u16) -> String {
    format!("http://{}", address(port))
}
