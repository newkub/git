//! MCP server — JSON-RPC 2.0 over stdio (newline-delimited messages).
//!
//! Same transport shape as `apps/files`' MCP server: `initialize`,
//! `notifications/initialized`, `ping`, `tools/list`, `tools/call`.
//! Git operations go through the same `GitUseCase` the CLI uses.

use std::io::{BufRead, Write};
use std::path::PathBuf;

use serde_json::{json, Value};

use crate::adapters::git::GitAdapter;
use crate::application::git::GitUseCase;

const PROTOCOL_VERSION: &str = "2024-11-05";

/// Serve MCP on stdin/stdout until EOF. Blocking; returns on stdin close.
pub fn serve() -> std::result::Result<(), String> {
	let stdin = std::io::stdin();
	let mut out = std::io::stdout().lock();
	for line in stdin.lock().lines() {
		let line = line.map_err(|e| format!("stdin: {e}"))?;
		let line = line.trim();
		if line.is_empty() {
			continue;
		}
		match serde_json::from_str::<Value>(line) {
			Ok(req) => handle(&req, &mut out),
			Err(e) => respond_err(&mut out, Value::Null, -32700, &format!("parse error: {e}")),
		}
	}
	Ok(())
}

fn handle(req: &Value, out: &mut impl Write) {
	let id = req.get("id").cloned();
	let method = req.get("method").and_then(Value::as_str).unwrap_or("");
	// Notifications (no id) never get a response.
	let Some(id) = id else { return };

	let result = match method {
		"initialize" => Ok(json!({
			"protocolVersion": PROTOCOL_VERSION,
			"capabilities": { "tools": {} },
			"serverInfo": { "name": "git", "version": env!("CARGO_PKG_VERSION") },
		})),
		"ping" => Ok(json!({})),
		"tools/list" => Ok(json!({ "tools": tools() })),
		"tools/call" => {
			let params = req.get("params").cloned().unwrap_or(Value::Null);
			call_tool(&params)
		}
		_ => {
			respond_err(out, id, -32601, &format!("method not found: {method}"));
			return;
		}
	};
	match result {
		Ok(v) => respond_ok(out, id, v),
		Err(e) => respond_err(out, id, -32602, &e),
	}
}

fn respond_ok(out: &mut impl Write, id: Value, result: Value) {
	let msg = json!({ "jsonrpc": "2.0", "id": id, "result": result });
	let _ = writeln!(out, "{msg}");
	let _ = out.flush();
}

fn respond_err(out: &mut impl Write, id: Value, code: i64, message: &str) {
	let msg = json!({
		"jsonrpc": "2.0",
		"id": id,
		"error": { "code": code, "message": message },
	});
	let _ = writeln!(out, "{msg}");
	let _ = out.flush();
}

fn str_arg<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
	args.get(key)
		.and_then(Value::as_str)
		.ok_or_else(|| format!("missing argument '{key}'"))
}

fn dir_arg(args: &Value) -> Result<PathBuf, String> {
	match args.get("path").and_then(Value::as_str) {
		Some(s) => Ok(PathBuf::from(s)),
		None => std::env::current_dir().map_err(|e| e.to_string()),
	}
}

fn tool_result(v: Value) -> Value {
	json!({
		"content": [{ "type": "text", "text": v.to_string() }],
	})
}

fn call_tool(params: &Value) -> std::result::Result<Value, String> {
	let name = params
		.get("name")
		.and_then(Value::as_str)
		.ok_or_else(|| "missing tool name".to_string())?;
	let args = params.get("arguments").cloned().unwrap_or(json!({}));
	let uc = GitUseCase::new(GitAdapter::new());

	let value = match name {
		"git_status" => {
			let dir = dir_arg(&args)?;
			let report = uc.status(&dir).map_err(|e| e.to_string())?;
			json!({ "report": format!("{report:?}") })
		}
		"git_log" => {
			let dir = dir_arg(&args)?;
			let count = args.get("count").and_then(Value::as_u64).unwrap_or(20) as usize;
			let log = uc.log(&dir, count).map_err(|e| e.to_string())?;
			json!({ "log": log })
		}
		"git_diff" => {
			let dir = dir_arg(&args)?;
			let file = args.get("file").and_then(Value::as_str);
			let diff = uc.diff(&dir, file).map_err(|e| e.to_string())?;
			json!({ "diff": diff })
		}
		"git_branches" => {
			let dir = dir_arg(&args)?;
			let branches = uc.branches(&dir).map_err(|e| e.to_string())?;
			json!({ "branches": branches })
		}
		"git_commit" => {
			let dir = dir_arg(&args)?;
			let message = str_arg(&args, "message")?;
			uc.commit(&dir, message).map_err(|e| e.to_string())?;
			json!({ "committed": message })
		}
		_ => return Err(format!("unknown tool: {name}")),
	};
	Ok(tool_result(value))
}

fn tools() -> Vec<Value> {
	vec![
		json!({"name":"git_status","description":"Git repository status report","inputSchema":{"type":"object","properties":{"path":{"type":"string","description":"Repo path (default cwd)"}}}}),
		json!({"name":"git_log","description":"Recent commit log","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"count":{"type":"integer"}},"required":[]}}),
		json!({"name":"git_diff","description":"Working-tree diff, optionally for one path","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"file":{"type":"string"}}}}),
		json!({"name":"git_branches","description":"List branches with current marker","inputSchema":{"type":"object","properties":{"path":{"type":"string"}}}}),
		json!({"name":"git_commit","description":"Commit staged changes with a message","inputSchema":{"type":"object","properties":{"path":{"type":"string"},"message":{"type":"string"}},"required":["message"]}}),
	]
}
