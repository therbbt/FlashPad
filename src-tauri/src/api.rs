//! FlashPad's local HTTP API: lets other tools on this machine (an editor
//! sending a pull request description, a chat client, a shell script) drop
//! text into FlashPad as a new note. See docs/api.md for the user-facing
//! reference.
//!
//! Off by default, switched on in Settings -> General. When on, it listens on
//! 127.0.0.1 only, and every request needs `Authorization: Bearer <token>`.
//! The token lives in `api.json` in the app data dir (readable only by the
//! user on Unix), so anything that can read it could already read the notes
//! database itself.
//!
//! Requests carrying an `Origin` header are refused outright. Browsers attach
//! one to every cross-origin request, and nothing legitimate (curl, scripts,
//! editor extensions) sends one, so this keeps any web page from talking to
//! the API even before the token check.
//!
//! The request handling (`handle`) is plain data in, data out - no tiny_http,
//! no Tauri - so it's unit tested below against an in-memory database. The
//! server thread around it only does I/O and the side effects `handle` asks
//! for (refreshing the UI, showing the window).

use crate::db::DbState;
use crate::notes::{self, Note, NoteInput};
use crate::profiles::{self, ConfigState};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};

const SETTINGS_FILE: &str = "api.json";
pub const DEFAULT_PORT: u16 = 47600;
/// Generous for any pasted text, small enough that a runaway client can't
/// make FlashPad buffer something huge in memory.
const MAX_BODY_BYTES: usize = 5 * 1024 * 1024;
/// Same cap the editor uses when it derives a title from a note's first line.
const MAX_DERIVED_TITLE_CHARS: usize = 80;

/// Event the frontend listens for to pick up a note the API just created.
pub const NOTE_CREATED_EVENT: &str = "api:note-created";

/// Set by the frontend whenever it switches between a local database and a
/// cloud notebook. Cloud notebooks live only in the frontend (Supabase), so
/// while one is open, writing to the local database would put the note
/// somewhere the user isn't looking - the API refuses instead.
static CLOUD_BACKEND_ACTIVE: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ApiSettings {
    enabled: bool,
    port: u16,
    token: String,
}

/// What Settings shows: the saved settings plus whether the server is
/// actually up, and why not if it failed to start (usually the port being
/// taken).
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiStatusDto {
    enabled: bool,
    port: u16,
    token: String,
    running: bool,
    error: Option<String>,
}

struct ApiRuntime {
    settings: ApiSettings,
    settings_path: PathBuf,
    server: Option<Arc<tiny_http::Server>>,
    error: Option<String>,
}

pub struct ApiState(Mutex<ApiRuntime>);

fn generate_token() -> Result<String, String> {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

fn load_settings(path: &Path) -> ApiSettings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<ApiSettings>(&s).ok())
        .filter(|s| !s.token.is_empty())
        .unwrap_or_else(|| ApiSettings {
            enabled: false,
            port: DEFAULT_PORT,
            // Only fails if the OS has no randomness source at all, in which
            // case the token stays empty and every request is refused.
            token: generate_token().unwrap_or_default(),
        })
}

fn save_settings(path: &Path, settings: &ApiSettings) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let contents = serde_json::to_string_pretty(settings).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("json.tmp");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp).map_err(|e| e.to_string())?;
    std::io::Write::write_all(&mut file, contents.as_bytes()).map_err(|e| e.to_string())?;
    drop(file);
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

impl ApiState {
    /// Loads (creating on first run) the API settings and starts the server
    /// if it was left on. A failure to start is kept for Settings to show,
    /// never fatal to the app.
    pub fn init(app: &AppHandle, data_dir: &Path) -> ApiState {
        let settings_path = data_dir.join(SETTINGS_FILE);
        let settings = load_settings(&settings_path);
        if !settings_path.exists() {
            let _ = save_settings(&settings_path, &settings);
        }
        let mut runtime = ApiRuntime {
            settings,
            settings_path,
            server: None,
            error: None,
        };
        if runtime.settings.enabled {
            start(app, &mut runtime);
        }
        ApiState(Mutex::new(runtime))
    }
}

fn start(app: &AppHandle, runtime: &mut ApiRuntime) {
    stop(runtime);
    match tiny_http::Server::http(("127.0.0.1", runtime.settings.port)) {
        Ok(server) => {
            let server = Arc::new(server);
            runtime.server = Some(server.clone());
            runtime.error = None;
            let app = app.clone();
            std::thread::spawn(move || {
                // Ends when stop() calls unblock().
                for request in server.incoming_requests() {
                    serve(&app, request);
                }
            });
        }
        Err(err) => {
            runtime.error = Some(format!(
                "Couldn't listen on port {}: {err}",
                runtime.settings.port
            ));
            eprintln!("[flashpad-api] {}", runtime.error.as_deref().unwrap_or_default());
        }
    }
}

fn stop(runtime: &mut ApiRuntime) {
    if let Some(server) = runtime.server.take() {
        server.unblock();
    }
    runtime.error = None;
}

fn status_dto(runtime: &ApiRuntime) -> ApiStatusDto {
    ApiStatusDto {
        enabled: runtime.settings.enabled,
        port: runtime.settings.port,
        token: runtime.settings.token.clone(),
        running: runtime.server.is_some(),
        error: runtime.error.clone(),
    }
}

// ---------- request handling (pure) ----------

/// Everything `handle` needs from the outside world, gathered by `serve`.
struct Context<'a> {
    token: &'a str,
    conn: Option<&'a Connection>,
    cloud_active: bool,
    database: Option<DatabaseRef>,
    version: &'a str,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct DatabaseRef {
    id: u32,
    name: String,
}

struct Request<'a> {
    method: &'a str,
    path: &'a str,
    authorization: Option<&'a str>,
    has_origin: bool,
    body: &'a [u8],
}

#[derive(Debug)]
struct Response {
    status: u16,
    body: serde_json::Value,
    /// Set when a note was created: tells `serve` to refresh the UI, and
    /// whether to bring the window up on it.
    created: Option<CreatedNote>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct CreatedNote {
    id: i64,
    parent_id: Option<i64>,
    show: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateNoteBody {
    content: String,
    title: Option<String>,
    #[serde(default = "default_true")]
    markdown: bool,
    folder: Option<String>,
    parent_id: Option<i64>,
    #[serde(default)]
    show: bool,
}

fn default_true() -> bool {
    true
}

fn error(status: u16, message: impl Into<String>) -> Response {
    Response {
        status,
        body: serde_json::json!({ "error": message.into() }),
        created: None,
    }
}

/// Compares in constant time, so the token can't be guessed a byte at a time
/// from how long a refusal takes.
fn tokens_match(given: &str, expected: &str) -> bool {
    if expected.is_empty() || given.len() != expected.len() {
        return false;
    }
    given
        .bytes()
        .zip(expected.bytes())
        .fold(0u8, |acc, (a, b)| acc | (a ^ b))
        == 0
}

fn handle(req: &Request, ctx: &Context) -> Response {
    if req.has_origin {
        return error(403, "Requests from web pages are not allowed.");
    }
    // The scheme name is case-insensitive (RFC 9110), the token isn't.
    let given = req
        .authorization
        .map(str::trim)
        .and_then(|h| h.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("Bearer"))
        .map(|(_, token)| token.trim())
        .unwrap_or("");
    if !tokens_match(given, ctx.token) {
        return error(401, "Missing or wrong API token. Copy it from Settings -> General -> Local API.");
    }

    // Ignore a query string; no endpoint takes one.
    let path = req.path.split('?').next().unwrap_or("").trim_end_matches('/');
    match (req.method, path) {
        ("GET", "/v1/status") => Response {
            status: 200,
            body: serde_json::json!({
                "app": "FlashPad",
                "version": ctx.version,
                "database": ctx.database,
                "cloudNotebookOpen": ctx.cloud_active,
            }),
            created: None,
        },
        ("POST", "/v1/notes") => create_note(req.body, ctx),
        (_, "/v1/status" | "/v1/notes") => error(405, "Method not allowed."),
        _ => error(404, "Not found."),
    }
}

fn create_note(body: &[u8], ctx: &Context) -> Response {
    let input: CreateNoteBody = match serde_json::from_slice(body) {
        Ok(input) => input,
        Err(err) => return error(400, format!("Invalid JSON body: {err}")),
    };
    if input.folder.is_some() && input.parent_id.is_some() {
        return error(400, "Send either \"folder\" or \"parentId\", not both.");
    }
    if ctx.cloud_active {
        return error(
            409,
            "A cloud notebook is open in FlashPad. The API only writes to local databases - switch to one first.",
        );
    }
    let Some(conn) = ctx.conn else {
        return error(503, "FlashPad's database is unavailable.");
    };

    let parent_id = match (&input.folder, input.parent_id) {
        (Some(folder), _) => match find_or_create_folder(conn, folder) {
            Ok(id) => Some(id),
            Err(err) => return error(400, err),
        },
        (None, Some(id)) => match notes::find_note(conn, id) {
            Ok(_) => Some(id),
            Err(_) => return error(404, format!("No note with id {id}.")),
        },
        (None, None) => None,
    };

    let title = input
        .title
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| derive_title(&input.content, input.markdown));

    let note = match notes::insert_note(
        conn,
        NoteInput {
            title: Some(title),
            content: Some(input.content),
            parent_id,
            is_markdown: Some(input.markdown),
            ..Default::default()
        },
    ) {
        Ok(note) => note,
        Err(err) => return error(500, err),
    };

    Response {
        status: 201,
        created: Some(CreatedNote {
            id: note.id,
            parent_id: note.parent_id,
            show: input.show,
        }),
        body: serde_json::json!({ "note": note_json(&note), "database": ctx.database }),
    }
}

fn note_json(note: &Note) -> serde_json::Value {
    serde_json::json!({
        "id": note.id,
        "title": note.title,
        "parentId": note.parent_id,
        "isMarkdown": note.is_markdown,
        "createdAt": note.created_at,
    })
}

/// Mirrors the editor's own rule for untitled notes: the first non-empty
/// line, minus a markdown heading marker, capped at 80 characters.
fn derive_title(content: &str, markdown: bool) -> String {
    let first = content.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    let cleaned = if markdown {
        first.trim_start_matches('#').trim_start()
    } else {
        first
    };
    if cleaned.is_empty() {
        return "Untitled".to_string();
    }
    cleaned.chars().take(MAX_DERIVED_TITLE_CHARS).collect()
}

/// A top-level note with this title (case-insensitive), created if missing -
/// lets a client keep everything it sends under e.g. "Pull requests".
fn find_or_create_folder(conn: &Connection, folder: &str) -> Result<i64, String> {
    let title = folder.trim();
    if title.is_empty() {
        return Err("\"folder\" can't be empty.".into());
    }
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM notes WHERE parent_id IS NULL AND lower(trim(title)) = lower(?1) ORDER BY sort_order LIMIT 1",
            params![title],
            |row| row.get(0),
        )
        .ok();
    if let Some(id) = existing {
        return Ok(id);
    }
    notes::insert_note(
        conn,
        NoteInput {
            title: Some(title.to_string()),
            content: Some(String::new()),
            ..Default::default()
        },
    )
    .map(|n| n.id)
}

// ---------- server glue ----------

fn serve(app: &AppHandle, mut request: tiny_http::Request) {
    let response = match read_request(&mut request) {
        Ok(incoming) => run_handle(app, &incoming.as_request()),
        Err(response) => response,
    };

    if let Some(created) = &response.created {
        if created.show {
            crate::show_main_window(app);
        }
        let _ = app.emit(NOTE_CREATED_EVENT, created.clone());
    }

    respond(request, &response);
}

/// A request's method, path, the two headers `handle` cares about, and its
/// body, read off the socket.
struct IncomingRequest {
    method: String,
    path: String,
    authorization: Option<String>,
    has_origin: bool,
    body: Vec<u8>,
}

impl IncomingRequest {
    fn as_request(&self) -> Request<'_> {
        Request {
            method: &self.method,
            path: &self.path,
            authorization: self.authorization.as_deref(),
            has_origin: self.has_origin,
            body: &self.body,
        }
    }
}

fn read_request(request: &mut tiny_http::Request) -> Result<IncomingRequest, Response> {
    let header = |name: &str| {
        request
            .headers()
            .iter()
            .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
            .map(|h| h.value.as_str().to_string())
    };
    let authorization = header("Authorization");
    let has_origin = header("Origin").is_some();
    let method = request.method().as_str().to_string();
    let path = request.url().to_string();

    if request.body_length().is_some_and(|len| len > MAX_BODY_BYTES) {
        return Err(error(413, "Body too large (limit 5 MB)."));
    }
    let mut body = Vec::new();
    request
        .as_reader()
        .take(MAX_BODY_BYTES as u64 + 1)
        .read_to_end(&mut body)
        .map_err(|_| error(400, "Couldn't read the request body."))?;
    if body.len() > MAX_BODY_BYTES {
        return Err(error(413, "Body too large (limit 5 MB)."));
    }

    Ok(IncomingRequest {
        method,
        path,
        authorization,
        has_origin,
        body,
    })
}

fn respond(request: tiny_http::Request, response: &Response) {
    let json = serde_json::to_vec(&response.body).unwrap_or_default();
    let http_response = tiny_http::Response::from_data(json)
        .with_status_code(response.status)
        .with_header(
            tiny_http::Header::from_bytes("Content-Type", "application/json; charset=utf-8")
                .expect("static header is valid"),
        );
    let _ = request.respond(http_response);
}

fn run_handle(app: &AppHandle, request: &Request) -> Response {
    let Some(api) = app.try_state::<ApiState>() else {
        return error(503, "FlashPad is still starting.");
    };
    let token = match api.0.lock() {
        Ok(runtime) => runtime.settings.token.clone(),
        Err(_) => return error(500, "Internal error."),
    };
    let database = app.try_state::<ConfigState>().and_then(|config| {
        let config = config.0.lock().ok()?;
        profiles::active_database(&config).ok().map(|p| DatabaseRef {
            id: p.id,
            name: p.name.clone(),
        })
    });
    let version = app.package_info().version.to_string();
    let Some(db) = app.try_state::<DbState>() else {
        return error(503, "FlashPad is still starting.");
    };
    let Ok(guard) = db.0.lock() else {
        return error(500, "Internal error.");
    };

    handle(
        request,
        &Context {
            token: &token,
            conn: guard.as_ref(),
            cloud_active: CLOUD_BACKEND_ACTIVE.load(Ordering::SeqCst),
            database,
            version: &version,
        },
    )
}

// ---------- Tauri commands ----------

#[tauri::command]
pub fn get_api_settings(api: State<ApiState>) -> Result<ApiStatusDto, String> {
    let runtime = api.0.lock().map_err(|e| e.to_string())?;
    Ok(status_dto(&runtime))
}

#[tauri::command]
pub fn set_api_enabled(app: AppHandle, api: State<ApiState>, enabled: bool) -> Result<ApiStatusDto, String> {
    let mut runtime = api.0.lock().map_err(|e| e.to_string())?;
    runtime.settings.enabled = enabled;
    save_settings(&runtime.settings_path, &runtime.settings)?;
    if enabled {
        start(&app, &mut runtime);
    } else {
        stop(&mut runtime);
    }
    Ok(status_dto(&runtime))
}

#[tauri::command]
pub fn set_api_port(app: AppHandle, api: State<ApiState>, port: u16) -> Result<ApiStatusDto, String> {
    if port < 1024 {
        return Err("Pick a port from 1024 to 65535.".into());
    }
    let mut runtime = api.0.lock().map_err(|e| e.to_string())?;
    runtime.settings.port = port;
    save_settings(&runtime.settings_path, &runtime.settings)?;
    if runtime.settings.enabled {
        start(&app, &mut runtime);
    }
    Ok(status_dto(&runtime))
}

#[tauri::command]
pub fn regenerate_api_token(api: State<ApiState>) -> Result<ApiStatusDto, String> {
    let mut runtime = api.0.lock().map_err(|e| e.to_string())?;
    runtime.settings.token = generate_token()?;
    save_settings(&runtime.settings_path, &runtime.settings)?;
    Ok(status_dto(&runtime))
}

#[tauri::command]
pub fn set_cloud_backend_active(active: bool) {
    CLOUD_BACKEND_ACTIVE.store(active, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOKEN: &str = "secret-token";

    fn conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::ensure_schema(&conn).unwrap();
        conn
    }

    fn ctx(conn: &Connection) -> Context<'_> {
        Context {
            token: TOKEN,
            conn: Some(conn),
            cloud_active: false,
            database: Some(DatabaseRef { id: 1, name: "Default".into() }),
            version: "0.0.0",
        }
    }

    fn post(body: &str) -> Request<'_> {
        Request {
            method: "POST",
            path: "/v1/notes",
            authorization: Some("Bearer secret-token"),
            has_origin: false,
            body: body.as_bytes(),
        }
    }

    #[test]
    fn rejects_missing_or_wrong_token() {
        let conn = conn();
        let mut req = post(r#"{"content":"x"}"#);
        req.authorization = None;
        assert_eq!(handle(&req, &ctx(&conn)).status, 401);
        req.authorization = Some("Bearer nope");
        assert_eq!(handle(&req, &ctx(&conn)).status, 401);
    }

    #[test]
    fn empty_configured_token_refuses_everything() {
        let conn = conn();
        let mut c = ctx(&conn);
        c.token = "";
        let mut req = post(r#"{"content":"x"}"#);
        req.authorization = Some("Bearer ");
        assert_eq!(handle(&req, &c).status, 401);
    }

    #[test]
    fn rejects_browser_requests_even_with_token() {
        let conn = conn();
        let mut req = post(r#"{"content":"x"}"#);
        req.has_origin = true;
        assert_eq!(handle(&req, &ctx(&conn)).status, 403);
    }

    #[test]
    fn status_reports_version_and_database() {
        let conn = conn();
        let req = Request { method: "GET", path: "/v1/status", ..post("") };
        let res = handle(&req, &ctx(&conn));
        assert_eq!(res.status, 200);
        assert_eq!(res.body["database"]["name"], "Default");
        assert_eq!(res.body["version"], "0.0.0");
    }

    #[test]
    fn creates_a_markdown_note_titled_from_its_first_line() {
        let conn = conn();
        let res = handle(&post(r##"{"content":"# Fix the parser\n\nBody"}"##), &ctx(&conn));
        assert_eq!(res.status, 201);
        assert_eq!(res.body["note"]["title"], "Fix the parser");
        assert_eq!(res.body["note"]["isMarkdown"], true);
        let created = res.created.unwrap();
        let note = notes::find_note(&conn, created.id).unwrap();
        assert_eq!(note.content, "# Fix the parser\n\nBody");
        assert!(!created.show);
    }

    #[test]
    fn explicit_title_and_plain_text() {
        let conn = conn();
        let res = handle(
            &post(r#"{"content":"hello","title":"  Chat log ","markdown":false,"show":true}"#),
            &ctx(&conn),
        );
        assert_eq!(res.status, 201);
        assert_eq!(res.body["note"]["title"], "Chat log");
        assert_eq!(res.body["note"]["isMarkdown"], false);
        assert!(res.created.unwrap().show);
    }

    #[test]
    fn folder_is_created_once_then_reused() {
        let conn = conn();
        let first = handle(&post(r#"{"content":"a","folder":"Pull requests"}"#), &ctx(&conn));
        let second = handle(&post(r#"{"content":"b","folder":"pull requests"}"#), &ctx(&conn));
        let p1 = first.body["note"]["parentId"].as_i64().unwrap();
        let p2 = second.body["note"]["parentId"].as_i64().unwrap();
        assert_eq!(p1, p2);
        assert_eq!(notes::find_note(&conn, p1).unwrap().title, "Pull requests");
    }

    #[test]
    fn unknown_parent_is_404_and_folder_plus_parent_is_400() {
        let conn = conn();
        assert_eq!(handle(&post(r#"{"content":"a","parentId":999}"#), &ctx(&conn)).status, 404);
        assert_eq!(
            handle(&post(r#"{"content":"a","parentId":1,"folder":"x"}"#), &ctx(&conn)).status,
            400
        );
    }

    #[test]
    fn bad_bodies_are_400() {
        let conn = conn();
        assert_eq!(handle(&post("not json"), &ctx(&conn)).status, 400);
        assert_eq!(handle(&post(r#"{"title":"no content"}"#), &ctx(&conn)).status, 400);
        assert_eq!(handle(&post(r#"{"content":"x","typo":1}"#), &ctx(&conn)).status, 400);
    }

    #[test]
    fn refuses_while_a_cloud_notebook_is_open() {
        let conn = conn();
        let mut c = ctx(&conn);
        c.cloud_active = true;
        assert_eq!(handle(&post(r#"{"content":"x"}"#), &c).status, 409);
    }

    #[test]
    fn no_database_is_503() {
        let conn = conn();
        let mut c = ctx(&conn);
        c.conn = None;
        assert_eq!(handle(&post(r#"{"content":"x"}"#), &c).status, 503);
    }

    #[test]
    fn unknown_routes_and_methods() {
        let conn = conn();
        let req = Request { path: "/v1/nope", ..post("") };
        assert_eq!(handle(&req, &ctx(&conn)).status, 404);
        let req = Request { method: "DELETE", ..post("") };
        assert_eq!(handle(&req, &ctx(&conn)).status, 405);
    }

    /// Runs one raw HTTP request through a real tiny_http server: the
    /// socket-reading and response-writing glue around `handle`.
    fn over_http(raw: String) -> String {
        use std::io::Write;
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let addr = server.server_addr().to_ip().unwrap();
        let client = std::thread::spawn(move || {
            let mut stream = std::net::TcpStream::connect(addr).unwrap();
            stream.write_all(raw.as_bytes()).unwrap();
            let mut out = String::new();
            stream.read_to_string(&mut out).unwrap();
            out
        });
        let mut request = server.recv().unwrap();
        let conn = conn();
        let response = match read_request(&mut request) {
            Ok(incoming) => handle(&incoming.as_request(), &ctx(&conn)),
            Err(response) => response,
        };
        respond(request, &response);
        client.join().unwrap()
    }

    fn raw_post(headers: &str, body: &str) -> String {
        format!(
            "POST /v1/notes HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n{headers}Content-Length: {}\r\n\r\n{body}",
            body.len()
        )
    }

    #[test]
    fn http_round_trip_creates_a_note() {
        let out = over_http(raw_post(
            "authorization: bearer secret-token\r\nContent-Type: application/json\r\n",
            r##"{"content":"# Over the wire"}"##,
        ));
        assert!(out.starts_with("HTTP/1.1 201"), "{out}");
        assert!(out.contains("application/json"), "{out}");
        assert!(out.contains(r#""title":"Over the wire""#), "{out}");
    }

    #[test]
    fn http_origin_header_is_refused() {
        let out = over_http(raw_post(
            "Authorization: Bearer secret-token\r\nOrigin: https://evil.example\r\n",
            r#"{"content":"x"}"#,
        ));
        assert!(out.starts_with("HTTP/1.1 403"), "{out}");
    }

    #[test]
    fn http_oversized_body_is_413() {
        let raw = format!(
            "POST /v1/notes HTTP/1.1\r\nHost: x\r\nConnection: close\r\nAuthorization: Bearer secret-token\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        let out = over_http(raw);
        assert!(out.starts_with("HTTP/1.1 413"), "{out}");
    }

    #[test]
    fn derive_title_rules() {
        assert_eq!(derive_title("\n\n  ## Hi there\nmore", true), "Hi there");
        assert_eq!(derive_title("## kept", false), "## kept");
        assert_eq!(derive_title("   ", true), "Untitled");
        assert_eq!(derive_title(&"é".repeat(100), false).chars().count(), 80);
    }

    #[test]
    fn settings_round_trip_with_a_fresh_token() {
        let dir = std::env::temp_dir().join(format!("flashpad-api-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join(SETTINGS_FILE);
        let settings = load_settings(&path);
        assert!(!settings.enabled);
        assert_eq!(settings.port, DEFAULT_PORT);
        assert_eq!(settings.token.len(), 64);
        save_settings(&path, &settings).unwrap();
        assert_eq!(load_settings(&path).token, settings.token);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
