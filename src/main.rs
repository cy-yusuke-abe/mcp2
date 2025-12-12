use tokio::io::{stdin, AsyncBufReadExt, BufReader};
use serde_json::{json, Value};
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Mutex;
use once_cell::sync::Lazy;

// Global memo storage
static MEMO: Lazy<Mutex<String>> = Lazy::new(|| Mutex::new(String::new()));

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Get the directory where the executable is located
    let exe_path = std::env::current_exe()?;
    let log_path = exe_path.parent().unwrap().join("mcp1.log");

    let mut log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;

    writeln!(log_file, "[DEBUG] MCP server starting... (log: {})", log_path.display())?;

    let reader = BufReader::new(stdin());
    let mut lines = reader.lines();

    while let Some(line) = lines.next_line().await? {
        writeln!(log_file, "[DEBUG] Received request: {}", line)?;

        if let Ok(json) = serde_json::from_str::<Value>(&line) {
            let response = handle_rpc(json)?;

            if !response.is_empty() {
                writeln!(log_file, "[DEBUG] Sending response: {}", response)?;
                println!("{}", response);
            } else {
                writeln!(log_file, "[DEBUG] No response (notification)")?;
            }
        } else {
            writeln!(log_file, "[DEBUG] Failed to parse JSON: {}", line)?;
        }
    }

    writeln!(log_file, "[DEBUG] MCP server shutting down...")?;
    Ok(())
}

fn handle_rpc(request: Value) -> anyhow::Result<String> {
    let method = request["method"].as_str().unwrap_or("");
    let id = request.get("id").cloned();

    let response = match method {
        "initialize" => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": {
                        "tools": {}
                    },
                    "serverInfo": {
                        "name": "mcp1",
                        "version": "0.1.0",
                        "capabilities": {
                            "resources": {},
                            "tools": {},
                        },
                    },
                },
            })
        },
        "initialized" | "notifications/initialized" => {
            // Notification - no response needed
            return Ok(String::new());
        },
        "tools/list" => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": [
                        {
                            "name": "write_memo",
                            "description": "メモを記録する",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "value": {
                                        "type": "string",
                                        "description": "記録する文字列"
                                    }
                                },
                                "required": ["value"],
                            "additionalProperties": false,
                            "schema": "http://json-schema.org/draft-07/schema#"
                            }
                        },
                        {
                            "name": "read_memo",
                            "description": "メモを読み出す",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                },
                                "required": [],
                            "additionalProperties": false,
                            "schema": "http://json-schema.org/draft-07/schema#"
                            }
                        }
                    ]
                }
            })
        },
        "tools/call" => {
            let tool_name = request["params"]["name"].as_str().unwrap_or("");

            match tool_name {
                "write_memo" => {
                    let memo = request["params"]["arguments"]["value"].as_str().unwrap_or("");
                    // Save memo to memory
                    if let Ok(mut memo_storage) = MEMO.lock() {
                        *memo_storage = memo.to_string();
                    }
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [
                                {
                                    "type": "text",
                                    "text": "memorized"
                                }
                            ]
                        }
                    })
                },
                "read_memo" => {
                    // Retrieve memo from memory
                    let memo_text = if let Ok(memo_storage) = MEMO.lock() {
                        memo_storage.clone()
                    } else {
                        String::from("(failed to read memo)")
                    };

                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [
                                {
                                    "type": "text",
                                    "text": memo_text
                                }
                            ]
                        }
                    })
                },
                _ => {
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": {
                            "code": -32602,
                            "message": "Unknown tool"
                        }
                    })
                }
            }
        },
        _ => {
            json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": "Method not found"
                }
            })
        }
    };

    Ok(response.to_string())
}

