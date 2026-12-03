//! Minimal JSON-RPC 2.0 dispatch for MCP (initialize, tools, ping).

use serde_json::{json, Value};

use crate::tools::{self, ToolError};

pub fn handle_line(text: &str) -> Option<String> {
    let request: Value = match serde_json::from_str::<Value>(text) {
        Ok(value) if value.is_object() => value,
        _ => {
            return Some(response(
                Value::Null,
                None,
                Some(error(-32700, "Parse error")),
            ))
        }
    };
    if request.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Some(response(
            request.get("id").cloned().unwrap_or(Value::Null),
            None,
            Some(error(-32600, "Invalid Request")),
        ));
    }
    let id = request.get("id").cloned()?;
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    let result = match method {
        "initialize" => Ok(json!({
            "protocolVersion": "2025-06-18",
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "coresmart-mcp", "version": "0.1.0"},
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({"tools": tools::list()})),
        "tools/call" => call_tool(&request),
        _ => Err(error(-32601, "Method not found")),
    };
    Some(match result {
        Ok(value) => response(id, Some(value), None),
        Err(failure) => response(id, None, Some(failure)),
    })
}

fn response(id: Value, result: Option<Value>, failure: Option<Value>) -> String {
    let mut value = json!({"jsonrpc": "2.0", "id": id});
    if let Some(result) = result {
        value["result"] = result;
    }
    if let Some(failure) = failure {
        value["error"] = failure;
    }
    value.to_string()
}

fn error(code: i32, message: &str) -> Value {
    json!({"code": code, "message": message})
}

fn call_tool(request: &Value) -> Result<Value, Value> {
    let params = request.get("params");
    let name = params
        .and_then(|value| value.get("name"))
        .and_then(Value::as_str)
        .ok_or_else(|| error(-32602, "Invalid params: name is required"))?;
    let args = params
        .and_then(|value| value.get("arguments"))
        .cloned()
        .unwrap_or_else(|| json!({}));
    match tools::call(name, &args) {
        Ok(value) => Ok(json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&value).unwrap_or_else(|_| value.to_string()),
            }],
            "isError": false,
        })),
        Err(ToolError::Unknown(unknown)) => Err(error(-32602, &format!("Unknown tool: {unknown}"))),
        Err(failure) => Ok(json!({
            "content": [{"type": "text", "text": failure.message()}],
            "isError": true,
        })),
    }
}
