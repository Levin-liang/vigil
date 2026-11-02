use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{json, Value};

const APP_BUNDLE_ID: &str = "com.vigil.desktop";
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(10);
const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
struct RuntimeFile {
    port: u16,
    token: String,
}

#[derive(Clone, Debug)]
struct ApiError {
    status: u16,
    code: String,
    message: String,
}

impl ApiError {
    fn unavailable(message: impl Into<String>) -> Self {
        Self {
            status: 0,
            code: "APP_UNAVAILABLE".into(),
            message: message.into(),
        }
    }
}

#[derive(Clone, Debug)]
struct Connection {
    base: String,
    token: String,
}

struct Client {
    agent: ureq::Agent,
    connection: Mutex<Connection>,
    session: Mutex<Option<String>>,
    ended: Mutex<Vec<String>>,
    client_name: Mutex<String>,
    client_version: Mutex<Option<String>>,
}

impl Client {
    fn new() -> Self {
        let agent = ureq::AgentBuilder::new().timeout(REQUEST_TIMEOUT).build();
        Self {
            agent,
            connection: Mutex::new(Connection {
                base: String::new(),
                token: String::new(),
            }),
            session: Mutex::new(None),
            ended: Mutex::new(Vec::new()),
            client_name: Mutex::new("MCP Client".into()),
            client_version: Mutex::new(None),
        }
    }

    fn set_identity(&self, name: Option<&str>, version: Option<&str>) {
        if let Some(name) = name.map(str::trim).filter(|name| !name.is_empty()) {
            if let Ok(mut client_name) = self.client_name.lock() {
                *client_name = name.chars().take(64).collect();
            }
        }
        if let Some(version) = version.map(str::trim).filter(|version| !version.is_empty()) {
            if let Ok(mut client_version) = self.client_version.lock() {
                *client_version = Some(version.chars().take(40).collect());
            }
        }
    }

    fn reconnect(&self) -> Result<(), String> {
        let (base, token) = connect(true)?;
        let mut connection = self
            .connection
            .lock()
            .map_err(|_| "connection state poisoned".to_string())?;
        *connection = Connection { base, token };
        drop(connection);
        self.clear_session();
        Ok(())
    }

    fn clear_session(&self) {
        if let Ok(mut session) = self.session.lock() {
            *session = None;
        }
    }

    fn ensure_session(&self) -> Result<String, ApiError> {
        if let Ok(session) = self.session.lock() {
            if let Some(id) = session.as_ref() {
                return Ok(id.clone());
            }
        }
        let result = self.register();
        match result {
            Ok(id) => Ok(id),
            Err(error) if error.status == 0 || error.code == "UNAUTHORIZED" => {
                self.reconnect()
                    .map_err(|message| ApiError::unavailable(message))?;
                self.register()
            }
            Err(error) => Err(error),
        }
    }

    fn register(&self) -> Result<String, ApiError> {
        let name = self
            .client_name
            .lock()
            .map(|name| name.clone())
            .unwrap_or_else(|_| "MCP Client".into());
        let version = self
            .client_version
            .lock()
            .ok()
            .and_then(|version| version.clone());
        let payload = json!({ "clientName": name, "clientVersion": version });
        let value = self.request("POST", "/v1/sessions", Some(payload))?;
        let id = value
            .get("sessionId")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if id.is_empty() {
            return Err(ApiError {
                status: 500,
                code: "BAD_RESPONSE".into(),
                message: "Vigil did not return a session id.".into(),
            });
        }
        if let Ok(mut session) = self.session.lock() {
            *session = Some(id.clone());
        }
        Ok(id)
    }

    fn request(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, ApiError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| ApiError::unavailable("connection state poisoned"))?
            .clone();
        if connection.base.is_empty() {
            return Err(ApiError::unavailable(
                "Vigil is not running yet. Retry once the app finishes launching.",
            ));
        }
        let url = format!("{}{}", connection.base, path);
        let request = self
            .agent
            .request(method, &url)
            .set("Authorization", &format!("Bearer {}", connection.token))
            .set("Content-Type", "application/json");
        let result = match body {
            Some(body) => {
                let text = serde_json::to_string(&body).unwrap_or_else(|_| "{}".into());
                request.send_string(&text)
            }
            None => request.call(),
        };
        match result {
            Ok(response) => {
                let text = response.into_string().unwrap_or_default();
                if text.trim().is_empty() {
                    return Ok(json!({ "ok": true }));
                }
                serde_json::from_str::<Value>(&text).map_err(|_| ApiError {
                    status: 500,
                    code: "BAD_RESPONSE".into(),
                    message: "Vigil returned an unreadable response.".into(),
                })
            }
            Err(ureq::Error::Status(status, response)) => {
                let text = response.into_string().unwrap_or_default();
                let value: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
                let code = value
                    .pointer("/error/code")
                    .and_then(Value::as_str)
                    .unwrap_or("HTTP_ERROR")
                    .to_string();
                let message = value
                    .pointer("/error/message")
                    .and_then(Value::as_str)
                    .unwrap_or("Vigil rejected the request.")
                    .to_string();
                Err(ApiError {
                    status,
                    code,
                    message,
                })
            }
            Err(ureq::Error::Transport(transport)) => Err(ApiError::unavailable(format!(
                "Cannot reach Vigil at 127.0.0.1: {transport}"
            ))),
        }
    }

    fn heartbeat_once(&self) -> Result<(), ApiError> {
        let session = self.session.lock().ok().and_then(|session| session.clone());
        let Some(session) = session else {
            return Ok(());
        };
        let result = self.request(
            "POST",
            &format!("/v1/sessions/{session}/heartbeat"),
            Some(json!({})),
        );
        match result {
            Ok(_) => Ok(()),
            Err(error) => {
                if error.status == 0
                    || error.code == "SESSION_NOT_FOUND"
                    || error.code == "UNAUTHORIZED"
                {
                    self.clear_session();
                }
                if error.code == "UNAUTHORIZED" {
                    let _ = self.reconnect();
                }
                Err(error)
            }
        }
    }

    fn with_session<F>(&self, mut action: F) -> Result<Value, ApiError>
    where
        F: FnMut(&str) -> Result<Value, ApiError>,
    {
        let mut attempts = 0;
        loop {
            attempts += 1;
            let session = self.ensure_session()?;
            match action(&session) {
                Ok(value) => return Ok(value),
                Err(error) if error.code == "SESSION_NOT_FOUND" && attempts <= 2 => {
                    self.clear_session();
                }
                Err(error)
                    if (error.status == 0 || error.code == "UNAUTHORIZED") && attempts <= 2 =>
                {
                    self.reconnect()
                        .map_err(|message| ApiError::unavailable(message))?;
                }
                Err(error) => return Err(error),
            }
        }
    }

    fn begin_task(&self, label: Option<String>, level: Option<String>) -> Result<Value, ApiError> {
        self.with_session(|session| {
            self.request(
                "POST",
                "/v1/tasks",
                Some(json!({ "sessionId": session, "label": label, "level": level })),
            )
        })
    }

    fn end_task(&self, task_id: Option<String>) -> Result<Value, ApiError> {
        let task_id = match task_id {
            Some(task_id) if !task_id.trim().is_empty() => task_id.trim().to_string(),
            _ => {
                let status = self.status()?;
                let latest = status
                    .get("sessionTasks")
                    .and_then(Value::as_array)
                    .and_then(|tasks| tasks.last())
                    .and_then(|task| task.get("id"))
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                if latest.is_empty() {
                    return Ok(json!({
                        "ended": true,
                        "endedCount": 0,
                        "note": "This session has no active tasks."
                    }));
                }
                latest
            }
        };
        if let Ok(ended) = self.ended.lock() {
            if ended.iter().any(|id| id == &task_id) {
                return Ok(json!({ "ended": true, "taskId": task_id, "repeat": true }));
            }
        }
        let value = self.with_session(|session| {
            self.request(
                "POST",
                &format!("/v1/tasks/{task_id}/end"),
                Some(json!({ "sessionId": session })),
            )
        })?;
        if let Ok(mut ended) = self.ended.lock() {
            ended.push(task_id.clone());
        }
        let mut value = value;
        if let Some(object) = value.as_object_mut() {
            object.insert("taskId".into(), json!(task_id));
            object.insert("ended".into(), json!(true));
        }
        Ok(value)
    }

    fn end_all_tasks(&self) -> Result<Value, ApiError> {
        let value = self.with_session(|session| {
            self.request(
                "POST",
                "/v1/tasks/end-all",
                Some(json!({ "sessionId": session })),
            )
        })?;
        if let Ok(mut ended) = self.ended.lock() {
            ended.clear();
        }
        Ok(value)
    }

    fn status(&self) -> Result<Value, ApiError> {
        self.with_session(|session| {
            self.request("GET", &format!("/v1/status?sessionId={session}"), None)
        })
    }

    fn close(&self) {
        let session = self
            .session
            .lock()
            .ok()
            .and_then(|mut session| session.take());
        if let Some(session) = session {
            let _ = self.request("DELETE", &format!("/v1/sessions/{session}"), None);
        }
    }
}

fn runtime_paths() -> Vec<PathBuf> {
    if let Ok(dir) = std::env::var("VIGIL_DATA_DIR") {
        return vec![PathBuf::from(dir).join("runtime.json")];
    }

    #[cfg(target_os = "windows")]
    {
        // Tauri 在 Windows 上把应用数据放在 %APPDATA%\<identifier>，
        // 同时兼容便携版可能使用的 %LOCALAPPDATA% 与 vigil 目录。
        let mut paths = Vec::new();
        for var in ["APPDATA", "LOCALAPPDATA"] {
            let Ok(base) = std::env::var(var) else {
                continue;
            };
            let base = PathBuf::from(base);
            paths.push(base.join(APP_BUNDLE_ID).join("runtime.json"));
            paths.push(base.join("vigil").join("runtime.json"));
        }
        return paths;
    }

    #[cfg(not(target_os = "windows"))]
    {
        let home = std::env::var("HOME").unwrap_or_default();
        let base = PathBuf::from(home).join("Library/Application Support");
        vec![
            base.join(APP_BUNDLE_ID).join("runtime.json"),
            base.join("vigil").join("runtime.json"),
        ]
    }
}

fn load_runtime() -> Option<RuntimeFile> {
    for path in runtime_paths() {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Ok(runtime) = serde_json::from_str::<RuntimeFile>(&text) {
            if runtime.port > 0 && !runtime.token.is_empty() {
                return Some(runtime);
            }
        }
    }
    None
}

fn healthy(port: u16) -> bool {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_millis(600))
        .build();
    match agent.get(&format!("http://127.0.0.1:{port}/health")).call() {
        Ok(response) => response.status() == 200,
        Err(_) => false,
    }
}

fn connect(allow_launch: bool) -> Result<(String, String), String> {
    if let Some(runtime) = load_runtime() {
        if healthy(runtime.port) {
            return Ok((format!("http://127.0.0.1:{}", runtime.port), runtime.token));
        }
    }
    if !allow_launch {
        return Err("Vigil is not running. Open Vigil and try again.".to_string());
    }
    launch_app();
    let deadline = Instant::now() + LAUNCH_TIMEOUT;
    while Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(250));
        if let Some(runtime) = load_runtime() {
            if healthy(runtime.port) {
                return Ok((format!("http://127.0.0.1:{}", runtime.port), runtime.token));
            }
        }
    }
    Err("Vigil did not start in time. Open Vigil manually and try again.".to_string())
}

fn launch_app() {
    #[cfg(target_os = "windows")]
    {
        if let Ok(path) = std::env::var("VIGIL_APP_PATH") {
            let _ = Command::new(path).spawn();
            return;
        }
        // 安装包把主程序和 sidecar 放在同一目录，直接启动主程序。
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                for name in ["Vigil.exe", "vigil.exe"] {
                    let candidate = dir.join(name);
                    if candidate.is_file() {
                        let _ = Command::new(candidate).spawn();
                        return;
                    }
                }
            }
        }
        let _ = Command::new("Vigil.exe").spawn();
        return;
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(path) = std::env::var("VIGIL_APP_PATH") {
            let _ = Command::new("open").arg(path).spawn();
            return;
        }
        let by_bundle = Command::new("open").args(["-b", APP_BUNDLE_ID]).spawn();
        if by_bundle.is_err() {
            let _ = Command::new("open").args(["-a", "Vigil"]).spawn();
        }
    }
}

fn tool_ok(value: &Value) -> Value {
    json!({
        "content": [{
            "type": "text",
            "text": serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".into())
        }],
        "isError": false
    })
}

fn tool_error(error: &ApiError) -> Value {
    json!({
        "content": [{
            "type": "text",
            "text": format!("{}: {}", error.code, error.message)
        }],
        "isError": true
    })
}

fn tools() -> Value {
    json!([
        {
            "name": "begin_task",
            "title": "Begin a guarded task",
            "description": "Start a task that requires the system to stay awake. Vigil holds a power lease until end_task is called, the session disconnects, the maximum duration is reached, the battery drops below the protection threshold, or the user releases it. Call this right before long-running work (builds, agents, downloads, browser automation). Use level to declare how much must stay awake; omit it to use the user's default.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "label": {
                        "type": "string",
                        "description": "Optional human-readable task label shown in the menu bar panel. Max 64 characters."
                    },
                    "level": {
                        "type": "string",
                        "enum": ["background", "screen", "interactive"],
                        "description": "background: only prevent system sleep, the display may turn off. screen: also keep the display on, but the screen may still lock. interactive: also keep the screen unlocked, required for browser or GUI automation. Omit to use the user's default level."
                    }
                },
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false,
                "openWorldHint": false
            }
        },
        {
            "name": "end_task",
            "title": "End a guarded task",
            "description": "Release the lease created by begin_task. You MUST call this when the task completes, fails, or is cancelled. Repeated calls for the same task are treated as success. If taskId is omitted, the most recently started task in this session is ended.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "taskId": {
                        "type": "string",
                        "description": "Task id returned by begin_task. Omit to end the latest task in this session."
                    }
                },
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        },
        {
            "name": "end_all_tasks",
            "title": "End all tasks in this session",
            "description": "End every task owned by this MCP session. Manual lamps and other sessions are never affected. Safe to call when there is nothing to release.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": true,
                "openWorldHint": false
            }
        },
        {
            "name": "get_status",
            "title": "Get Vigil status",
            "description": "Read whether the display is currently held awake, the number of active leases, this session's tasks, battery and power state, screen lock state, the per-task duration limit, and the time until the nearest lease expires. Other sessions are only counted, never named.",
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            },
            "annotations": {
                "readOnlyHint": true,
                "openWorldHint": false
            }
        }
    ])
}

fn initialize_result(message: &Value) -> Value {
    let version = message
        .pointer("/params/protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or("2025-06-18");
    json!({
        "protocolVersion": version,
        "capabilities": {
            "tools": { "listChanged": false }
        },
        "serverInfo": {
            "name": "vigil-mcp",
            "title": "Vigil",
            "version": env!("CARGO_PKG_VERSION")
        },
        "instructions": "Vigil keeps the system awake while an agent task is running. Call begin_task before long-running work, and you MUST call end_task when the task completes, fails, or is cancelled. Pass level=background for builds, downloads, and other headless work; pass level=interactive for browser or GUI automation that needs an unlocked screen."
    })
}

fn call_tool(client: &Arc<Client>, message: &Value) -> Value {
    let name = message
        .pointer("/params/name")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let args = message
        .pointer("/params/arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let result = match name {
        "begin_task" => {
            let label = args
                .get("label")
                .and_then(Value::as_str)
                .map(|label| label.to_string());
            let level = match args.get("level").and_then(Value::as_str) {
                None => None,
                Some(value @ ("background" | "screen" | "interactive")) => Some(value.to_string()),
                Some(other) => {
                    return tool_error(&ApiError {
                        status: 400,
                        code: "INVALID_ARGUMENT".into(),
                        message: format!(
                            "level must be one of background, screen, interactive (got {other})"
                        ),
                    });
                }
            };
            client.begin_task(label, level).map(|value| tool_ok(&value))
        }
        "end_task" => {
            let task_id = args
                .get("taskId")
                .and_then(Value::as_str)
                .map(|task_id| task_id.to_string());
            client.end_task(task_id).map(|value| tool_ok(&value))
        }
        "end_all_tasks" => client.end_all_tasks().map(|value| tool_ok(&value)),
        "get_status" => client.status().map(|value| tool_ok(&value)),
        other => Err(ApiError {
            status: 400,
            code: "INVALID_ARGUMENT".into(),
            message: format!("Unknown tool: {other}"),
        }),
    };
    match result {
        Ok(value) => value,
        Err(error) => tool_error(&error),
    }
}

fn write_message(out: &mut impl Write, message: &Value) {
    let _ = writeln!(out, "{message}");
    let _ = out.flush();
}

fn serve_stdio() {
    let client = Arc::new(Client::new());
    {
        let client = client.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(HEARTBEAT_INTERVAL);
            let _ = client.heartbeat_once();
        });
    }

    let stdin = io::stdin();
    let mut reader = io::BufReader::new(stdin.lock());
    let stdout = io::stdout();
    let mut out = stdout.lock();
    let mut initialized = false;
    let mut line = String::new();

    loop {
        line.clear();
        match reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {}
            Err(_) => break,
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let message: Value = match serde_json::from_str(trimmed) {
            Ok(message) => message,
            Err(_) => {
                write_message(
                    &mut out,
                    &json!({
                        "jsonrpc": "2.0",
                        "id": null,
                        "error": { "code": -32700, "message": "Parse error" }
                    }),
                );
                continue;
            }
        };

        let id = message.get("id").cloned();
        let method = message.get("method").and_then(Value::as_str).unwrap_or("");
        let Some(id) = id else {
            continue;
        };

        let response = match method {
            "initialize" => {
                initialized = true;
                client.set_identity(
                    message
                        .pointer("/params/clientInfo/name")
                        .and_then(Value::as_str),
                    message
                        .pointer("/params/clientInfo/version")
                        .and_then(Value::as_str),
                );
                let client = client.clone();
                std::thread::spawn(move || {
                    let _ = client.ensure_session();
                });
                json!({ "jsonrpc": "2.0", "id": id, "result": initialize_result(&message) })
            }
            "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": tools() }
            }),
            "tools/call" => {
                if !initialized {
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "error": { "code": -32002, "message": "Server not initialized" }
                    })
                } else {
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": call_tool(&client, &message)
                    })
                }
            }
            other => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": {
                    "code": -32601,
                    "message": format!("Method not found: {other}")
                }
            }),
        };
        write_message(&mut out, &response);
    }

    client.close();
}

fn doctor() {
    let runtime = load_runtime();
    let paths: Vec<String> = runtime_paths()
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect();
    let report = json!({
        "app": if runtime.is_some() { "running" } else { "not running" },
        "runtimePaths": paths,
        "port": runtime.as_ref().map(|runtime| runtime.port),
        "health": runtime.as_ref().map(|runtime| healthy(runtime.port)),
        "bridgePath": std::env::current_exe().map(|path| path.to_string_lossy().to_string()).unwrap_or_default(),
        "dataDir": std::env::var("VIGIL_DATA_DIR").ok(),
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&report).unwrap_or_default()
    );
}

fn status_command() {
    let client = Arc::new(Client::new());
    if let Err(error) = client.ensure_session() {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "ok": false,
                "code": error.code,
                "message": error.message
            }))
            .unwrap_or_default()
        );
        std::process::exit(1);
    }
    match client.status() {
        Ok(value) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({ "ok": true, "status": value }))
                    .unwrap_or_default()
            );
            client.close();
        }
        Err(error) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&json!({
                    "ok": false,
                    "code": error.code,
                    "message": error.message
                }))
                .unwrap_or_default()
            );
            client.close();
            std::process::exit(1);
        }
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("doctor") => doctor(),
        Some("status") => status_command(),
        Some("--version") | Some("-V") => println!("vigil-mcp {}", env!("CARGO_PKG_VERSION")),
        _ => serve_stdio(),
    }
}
