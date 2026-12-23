//! MCP sessions that outlive the program serving them.
//!
//! A client keeps the session id of its handshake and sends it on every
//! call. When the editor closes and opens again, whether by hand, after an
//! update, or by itself after a lost GPU, the new server did not know that
//! id and answered `Session not found (HTTP 404)`. Agents then doubted the
//! state of the project, though nothing had changed in it. Each handshake is
//! now kept on disk (the client's `initialize`, nothing of the project). A
//! call carrying an id this server never saw replays that handshake and is
//! answered, and calls arriving together for it wait for the same replay.
//! A session the client ends (`DELETE`) is removed, and copies older than
//! [`KEEP`] are cleared when the server starts.

use std::path::{Path, PathBuf};
use std::time::Duration;

use rmcp::transport::streamable_http_server::session::store::{
    SessionState, SessionStore, SessionStoreError,
};

/// How long a session nobody ended is kept.
const KEEP: Duration = Duration::from_hours(30 * 24);

/// Sessions kept as one JSON file each in a folder.
#[derive(Debug, Clone)]
pub(crate) struct FileSessions {
    dir: PathBuf,
}

impl FileSessions {
    /// Sessions in `dir`, which is made when the first one is kept. Old ones
    /// are cleared now.
    pub(crate) fn new(dir: PathBuf) -> Self {
        let sessions = Self { dir };
        sessions.clear_older_than(KEEP);
        sessions
    }

    /// The file of session `id`; `None` for an id that is not a plain name,
    /// so no id reaches outside the folder.
    fn file(&self, id: &str) -> Option<PathBuf> {
        let plain = !id.is_empty()
            && id.len() <= 128
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        plain.then(|| self.dir.join(format!("{id}.json")))
    }

    fn clear_older_than(&self, age: Duration) {
        let Ok(entries) = std::fs::read_dir(&self.dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let old = entry
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.elapsed().ok())
                .is_some_and(|elapsed| elapsed > age);
            if old && path.extension().is_some_and(|e| e == "json") {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

fn write(dir: &Path, path: &Path, json: &[u8]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, json)?;
    std::fs::rename(tmp, path)
}

#[async_trait::async_trait]
impl SessionStore for FileSessions {
    async fn load(&self, session_id: &str) -> Result<Option<SessionState>, SessionStoreError> {
        let Some(path) = self.file(session_id) else {
            return Ok(None);
        };
        match std::fs::read(&path) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes).ok()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(err) => Err(Box::new(err)),
        }
    }

    async fn store(&self, session_id: &str, state: &SessionState) -> Result<(), SessionStoreError> {
        let Some(path) = self.file(session_id) else {
            return Ok(());
        };
        let json = serde_json::to_vec(state)?;
        write(&self.dir, &path, &json)?;
        Ok(())
    }

    async fn delete(&self, session_id: &str) -> Result<(), SessionStoreError> {
        let Some(path) = self.file(session_id) else {
            return Ok(());
        };
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(err) => Err(Box::new(err)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> SessionState {
        let params: rmcp::model::InitializeRequestParams =
            serde_json::from_value(serde_json::json!({
                "protocolVersion": "2025-06-18",
                "capabilities": {},
                "clientInfo": {"name": "claude-code", "version": "2.0"}
            }))
            .unwrap();
        SessionState::new(params)
    }

    /// A session kept by one server is found by the next one, in the same
    /// folder, until the client ends it (#229).
    #[tokio::test]
    async fn a_session_outlives_the_server_that_opened_it() {
        let dir = std::env::temp_dir().join(format!("newera-sessions-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = FileSessions::new(dir.clone());
        first.store("abc-123", &state()).await.unwrap();
        let next = FileSessions::new(dir.clone());
        let found = next.load("abc-123").await.unwrap().expect("kept");
        assert_eq!(found.initialize_params.client_info.name, "claude-code");
        assert!(next.load("unknown").await.unwrap().is_none());
        next.delete("abc-123").await.unwrap();
        assert!(next.load("abc-123").await.unwrap().is_none());
        next.delete("abc-123").await.unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An id is a file name only when it is a plain one.
    #[tokio::test]
    async fn an_id_cannot_reach_outside_the_folder() {
        let sessions = FileSessions {
            dir: PathBuf::from("/nonexistent-newera-sessions"),
        };
        assert!(sessions.file("../../etc/passwd").is_none());
        assert!(sessions.file("a/b").is_none());
        assert!(sessions.file("").is_none());
        assert!(sessions.load("../x").await.unwrap().is_none());
        assert!(sessions.file("5f2c-AB_9").is_some());
    }

    async fn post(
        router: &axum::Router,
        session: Option<&str>,
        value: serde_json::Value,
    ) -> axum::response::Response {
        use tower::ServiceExt as _;
        let mut request = axum::http::Request::builder()
            .method("POST")
            .uri("/")
            .header("host", "localhost")
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream");
        if let Some(session) = session {
            request = request
                .header("mcp-session-id", session)
                .header("mcp-protocol-version", "2025-03-26");
        }
        router
            .clone()
            .oneshot(
                request
                    .body(axum::body::Body::from(value.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    /// A server of its own over the folder: what the editor opens each time.
    fn editor(dir: &Path) -> axum::Router {
        use rmcp::transport::streamable_http_server::{
            StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
        };
        let mut config = StreamableHttpServerConfig::default();
        config.session_store = Some(std::sync::Arc::new(FileSessions::new(dir.to_path_buf())));
        let document = newera_core::SharedDocument::default();
        axum::Router::new().fallback_service(StreamableHttpService::new(
            move || Ok(crate::NewEraMcp::new(document.clone())),
            std::sync::Arc::new(LocalSessionManager::default()),
            config,
        ))
    }

    /// The editor closes and opens again: the client's next call, with the
    /// session id of the first editor, is answered, not refused with 404
    /// (#229).
    #[tokio::test]
    async fn a_call_after_the_editor_reopened_is_answered() {
        let dir = std::env::temp_dir().join(format!("newera-sessions-http-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = editor(&dir);
        let response = post(
            &first,
            None,
            serde_json::json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
                "protocolVersion":"2025-03-26","capabilities":{},
                "clientInfo":{"name":"test","version":"1"}
            }}),
        )
        .await;
        assert!(response.status().is_success(), "{}", response.status());
        let session = response.headers()["mcp-session-id"]
            .to_str()
            .unwrap()
            .to_owned();
        let _ = axum::body::to_bytes(response.into_body(), usize::MAX).await;
        post(
            &first,
            Some(&session),
            serde_json::json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        )
        .await;
        drop(first);

        let reopened = editor(&dir);
        let response = post(
            &reopened,
            Some(&session),
            serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        )
        .await;
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body = String::from_utf8_lossy(&body);
        assert!(status.is_success(), "{status}: {body}");
        assert!(body.contains("\"tools\""), "{body}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn old_sessions_are_cleared() {
        let dir = std::env::temp_dir().join(format!("newera-sessions-old-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("x.json"), b"{}").unwrap();
        let sessions = FileSessions { dir: dir.clone() };
        sessions.clear_older_than(Duration::from_hours(1));
        assert!(dir.join("x.json").exists(), "recent");
        sessions.clear_older_than(Duration::ZERO);
        std::thread::sleep(Duration::from_millis(5));
        sessions.clear_older_than(Duration::ZERO);
        assert!(!dir.join("x.json").exists(), "old");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
