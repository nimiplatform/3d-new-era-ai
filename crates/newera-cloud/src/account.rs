//! The account: its page (projects, sign out, close), and what the editor in a
//! browser tab asks of it — who is signed in, and "this tab is mine".

use axum::Json;
use axum::extract::{Form, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use serde::Deserialize;
use serde_json::json;

use crate::login::{self, SESSION};
use crate::pages::{Lang, escape, page};
use crate::{AppState, accounts, secret};

fn close_token(session: &str) -> String {
    secret::hash(&format!("close:{session}"))
}

/// The account page.
pub async fn show(State(app): State<AppState>, headers: HeaderMap) -> Response {
    let lang = Lang::of(&headers);
    let Some(account) = login::signed_in(&app, &headers).await else {
        return Redirect::to("/login?return_to=/account").into_response();
    };
    let session = login::cookie(&headers, SESSION).unwrap_or_default();
    let body = format!(
        r#"<h1>{title}</h1>
<p>{email}</p>
{projects}
<a class="button" href="https://3dneweraai.com/app/">{editor}</a>
<a class="button ghost" href="/logout">{out}</a>
<details><summary class="muted">{close}</summary>
<form method="post" action="/account/close">
<p class="muted">{close_text}</p>
<input type="hidden" name="csrf" value="{csrf}">
<button class="ghost" type="submit">{close_button}</button>
</form>
</details>"#,
        title = lang.pick("Sua conta", "Your account"),
        email = escape(&account.email),
        projects = project_list(&app, &account.id, lang).await,
        editor = lang.pick("Abrir o editor", "Open the editor"),
        out = lang.pick("Sair", "Sign out"),
        close = lang.pick("Apagar a conta", "Close the account"),
        close_text = lang.pick(
            "Encerra o acesso na hora, desconecta as IAs ligadas a ela e apaga tudo em até 30 dias.",
            "Ends access at once, disconnects the AIs linked to it and deletes everything within 30 days."
        ),
        csrf = close_token(&session),
        close_button = lang.pick("Apagar minha conta", "Close my account"),
    );
    page(lang, lang.pick("Sua conta", "Your account"), &body).into_response()
}

/// The account's cloud projects, each with its download.
async fn project_list(app: &AppState, account: &str, lang: Lang) -> String {
    let rows: Vec<(String, String, i32)> = sqlx::query_as(
        "select id, name, size from projects where account_id = $1 order by updated_at desc",
    )
    .bind(account)
    .fetch_all(&app.db)
    .await
    .unwrap_or_default();
    if rows.is_empty() {
        return String::new();
    }
    let items = rows.iter().fold(String::new(), |mut out, (id, name, size)| {
        use std::fmt::Write as _;
        let _ = write!(
            out,
            r#"<li><a href="/account/projects/{id}">{name}.newera</a> <span class="muted">{kb} KB</span></li>"#,
            id = escape(id),
            name = escape(name),
            kb = size / 1024,
        );
        out
    });
    format!(
        r#"<p class="muted">{title}</p><ul>{items}</ul>"#,
        title = lang.pick(
            "Projetos na nuvem (baixe e abra no editor ou no app):",
            "Projects in the cloud (download, and open in the editor or the app):"
        ),
    )
}

/// What says which copy of a cloud project a response holds: the number of
/// writes it has had, and when the last was (ms since 1970). The editor
/// reads them to tell its own copy from an older or a newer one.
pub const REVISION: &str = "x-newera-revision";
/// See [`REVISION`].
pub const UPDATED: &str = "x-newera-updated";

/// A cloud project as a `.newera` file, for its owner, with its revision.
pub async fn download(
    State(app): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> Response {
    let Some(account) = login::signed_in(&app, &headers).await else {
        return Redirect::to("/login?return_to=/account").into_response();
    };
    let found: Option<(String, Vec<u8>, i64, i64)> = sqlx::query_as(
        "select name, data, revision, (extract(epoch from updated_at) * 1000)::bigint
         from projects where id = $1 and account_id = $2",
    )
    .bind(&id)
    .bind(&account.id)
    .fetch_optional(&app.db)
    .await
    .ok()
    .flatten();
    match found {
        Some((name, data, revision, updated)) => {
            let mut response =
                crate::files::download(&format!("{name}.newera"), "application/zip", data);
            let said = response.headers_mut();
            said.insert(REVISION, revision.into());
            said.insert(UPDATED, updated.into());
            response
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Where a project the editor sends is refused before it is written: not
/// from the site, nobody signed in, or not a project at all.
async fn incoming(
    app: &AppState,
    headers: &HeaderMap,
    body: &axum::body::Bytes,
) -> Result<accounts::Account, (StatusCode, &'static str)> {
    if !from_site(app, headers) {
        return Err((StatusCode::FORBIDDEN, "only the editor can write a project"));
    }
    let Some(account) = login::signed_in(app, headers).await else {
        return Err((StatusCode::UNAUTHORIZED, "sign in to keep the project"));
    };
    if !looks_like_a_project(body) {
        return Err((StatusCode::BAD_REQUEST, "not a .newera project"));
    }
    Ok(account)
}

/// Whether bytes have the shape of a `.newera`: a ZIP bundle or the plain
/// JSON. Only the head is read: unpacking what anyone signed in sends would
/// let a small, deeply compressed file take the server's memory.
fn looks_like_a_project(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
        || bytes
            .iter()
            .find(|b| !b.is_ascii_whitespace())
            .is_some_and(|b| *b == b'{')
}

/// Why the plan has no room for `size` more bytes beside the account's other
/// projects (all but `id`), if it has none.
async fn no_room(
    app: &AppState,
    account: &str,
    id: Option<&str>,
    size: usize,
) -> anyhow::Result<Option<String>> {
    let plan = accounts::plan_of(&app.db, account).await?;
    let others: i64 = sqlx::query_scalar(
        "select coalesce(sum(size), 0)::bigint from projects where account_id = $1 and id is distinct from $2",
    )
    .bind(account)
    .bind(id)
    .fetch_one(&app.db)
    .await?;
    let size = i64::try_from(size).unwrap_or(i64::MAX);
    Ok(plan.limits["storage_mb"]
        .as_i64()
        .map(|mb| mb * 1024 * 1024)
        .filter(|limit| others + size > *limit)
        .map(|limit| {
            format!(
                "not kept: the {} plan stores {} MB and this would take {} MB",
                plan.name,
                limit / 1024 / 1024,
                (others + size) / 1024 / 1024
            )
        }))
}

/// A written project as the statement that wrote it read it back: another
/// write landing just after cannot lend it its revision.
type Written = (String, String, i64, i32, i64, i64);

/// What [`Written`] reads back.
const WRITTEN: &str = "id, name, revision, size, extract(epoch from updated_at)::bigint,
    (extract(epoch from updated_at) * 1000)::bigint";

/// What the editor is told once a project is written: which, at what
/// revision, how big and when (`updated` in seconds exactly as the projects
/// list says it) — only after the database has it.
fn written((id, name, revision, size, updated, updated_ms): Written) -> Response {
    Json(json!({
        "saved": true,
        "id": id,
        "name": name,
        "cloud_revision": revision,
        "bytes": size,
        "updated": updated,
        "updated_ms": updated_ms,
    }))
    .into_response()
}

/// Makes `project` the account's active one, in the transaction that wrote
/// it: both or neither.
async fn activate_in(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    account: &str,
    project: &str,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into active_projects (account_id, project_id) values ($1, $2)
         on conflict (account_id) do update set project_id = $2",
    )
    .bind(account)
    .bind(project)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// `PUT /account/projects/{id}`: the editor in a browser tab keeps its
/// project in the account — after every change, and when its AI saves. The
/// project becomes the active one, so an AI that goes on after the tab
/// closes works on this copy, and the service's own open copy is let go.
pub async fn upload(
    State(app): State<AppState>,
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<String>,
    body: axum::body::Bytes,
) -> Response {
    let account = match incoming(&app, &headers, &body).await {
        Ok(account) => account,
        Err(refused) => return refused.into_response(),
    };
    match no_room(&app, &account.id, Some(&id), body.len()).await {
        Ok(Some(why)) => return (StatusCode::INSUFFICIENT_STORAGE, why).into_response(),
        Ok(None) => {}
        Err(err) => {
            tracing::error!("plan: {err}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    }
    let kept: sqlx::Result<Option<Written>> = async {
        let mut tx = app.db.begin().await?;
        let row: Option<Written> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "update projects set data = $1, size = $2, updated_at = now(), revision = revision + 1
             where id = $3 and account_id = $4 returning {WRITTEN}"
        )))
        .bind(body.as_ref())
        .bind(i32::try_from(body.len()).unwrap_or(i32::MAX))
        .bind(&id)
        .bind(&account.id)
        .fetch_optional(&mut *tx)
        .await?;
        if row.is_some() {
            activate_in(&mut tx, &account.id, &id).await?;
            tx.commit().await?;
        }
        Ok(row)
    }
    .await;
    match kept {
        Ok(Some(row)) => {
            app.engine.forget(&account.id);
            written(row)
        }
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(err) => {
            tracing::error!("writing a project: {err}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct NewProject {
    name: Option<String>,
}

/// `POST /account/projects?name=…`: a project the editor had only in the
/// tab, kept in the account as a new one (named after it, numbered when the
/// name is taken) and made the active one.
pub async fn create(
    State(app): State<AppState>,
    headers: HeaderMap,
    axum::extract::Query(asked): axum::extract::Query<NewProject>,
    body: axum::body::Bytes,
) -> Response {
    let account = match incoming(&app, &headers, &body).await {
        Ok(account) => account,
        Err(refused) => return refused.into_response(),
    };
    let plan = match accounts::plan_of(&app.db, &account.id).await {
        Ok(plan) => plan,
        Err(err) => {
            tracing::error!("plan: {err}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let count: i64 = sqlx::query_scalar("select count(*) from projects where account_id = $1")
        .bind(&account.id)
        .fetch_one(&app.db)
        .await
        .unwrap_or(0);
    if let Some(most) = plan.limits["projects"].as_i64()
        && count >= most
    {
        return (
            StatusCode::INSUFFICIENT_STORAGE,
            format!("not kept: the {} plan keeps {most} projects", plan.name),
        )
            .into_response();
    }
    match no_room(&app, &account.id, None, body.len()).await {
        Ok(Some(why)) => return (StatusCode::INSUFFICIENT_STORAGE, why).into_response(),
        Ok(None) => {}
        Err(err) => {
            tracing::error!("plan: {err}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    }
    let base = asked
        .name
        .as_deref()
        .map(crate::engine::clean_name)
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| format!("Projeto {}", count + 1));
    let id = secret::id();
    for n in 1..=50 {
        let name = if n == 1 {
            base.clone()
        } else {
            format!("{base} ({n})")
        };
        let made: sqlx::Result<Written> = async {
            let mut tx = app.db.begin().await?;
            let row: Written = sqlx::query_as(sqlx::AssertSqlSafe(format!(
                "insert into projects (id, account_id, name, data, size, revision)
                 values ($1, $2, $3, $4, $5, 1) returning {WRITTEN}"
            )))
            .bind(&id)
            .bind(&account.id)
            .bind(&name)
            .bind(body.as_ref())
            .bind(i32::try_from(body.len()).unwrap_or(i32::MAX))
            .fetch_one(&mut *tx)
            .await?;
            activate_in(&mut tx, &account.id, &id).await?;
            tx.commit().await?;
            Ok(row)
        }
        .await;
        match made {
            Ok(row) => {
                app.engine.forget(&account.id);
                return written(row);
            }
            // The name is taken: the next number. Anything else fails the same
            // way fifty times and ends below.
            Err(err) => tracing::debug!("a new project as {name}: {err}"),
        }
    }
    (StatusCode::CONFLICT, "no free name for the project").into_response()
}

#[derive(Debug, Deserialize)]
pub struct CloseForm {
    csrf: String,
}

/// Where signing in from the editor ends: the editor's own tab picks the
/// account up by itself, so this one only says so.
pub async fn done(State(app): State<AppState>, headers: HeaderMap) -> Response {
    let lang = Lang::of(&headers);
    let Some(account) = login::signed_in(&app, &headers).await else {
        return Redirect::to("/login?return_to=/account/done").into_response();
    };
    let body = format!(
        "<h1>{}</h1><p>{} <b>{}</b>.</p><p class=\"muted\">{}</p>",
        lang.pick("Pronto", "All set"),
        lang.pick("Você entrou como", "You are signed in as"),
        escape(&account.email),
        lang.pick(
            "Pode fechar esta aba e voltar para o editor: ele se conecta à sua conta sozinho.",
            "You can close this tab and go back to the editor: it links to your account by itself."
        ),
    );
    page(lang, lang.pick("Pronto", "All set"), &body).into_response()
}

/// Closes the account.
pub async fn close(
    State(app): State<AppState>,
    headers: HeaderMap,
    Form(f): Form<CloseForm>,
) -> Response {
    let lang = Lang::of(&headers);
    let Some(account) = login::signed_in(&app, &headers).await else {
        return Redirect::to("/login").into_response();
    };
    let session = login::cookie(&headers, SESSION).unwrap_or_default();
    if !secret::same(&f.csrf, &close_token(&session)) {
        return (StatusCode::BAD_REQUEST, "the form expired").into_response();
    }
    if let Err(err) = accounts::close(&app.db, &account.id).await {
        tracing::error!("closing an account: {err}");
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    let body = format!(
        "<h1>{}</h1><p class=\"muted\">{}</p>",
        lang.pick("Conta apagada", "Account closed"),
        lang.pick(
            "Tudo o que era dela some em até 30 dias.",
            "Everything that was in it goes within 30 days."
        )
    );
    let mut response = page(lang, "Account", &body).into_response();
    response.headers_mut().append(
        header::SET_COOKIE,
        header::HeaderValue::from_static(
            "newera_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0",
        ),
    );
    response
}

/// A request from the site with the person's cookie must come from the
/// site: the browser sets `Origin` and a page cannot forge it.
fn from_site(app: &AppState, headers: &HeaderMap) -> bool {
    headers
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|origin| app.config.site_origins.iter().any(|o| o == origin))
}

/// Who is signed in, for the editor's AI panel.
pub async fn me(State(app): State<AppState>, headers: HeaderMap) -> Response {
    let Some(account) = login::signed_in(&app, &headers).await else {
        return (StatusCode::UNAUTHORIZED, Json(json!({"signed_in": false}))).into_response();
    };
    let plan = accounts::plan_of(&app.db, &account.id).await.ok();
    Json(json!({
        "signed_in": true,
        "email": account.email,
        "plan": plan,
        "mcp_url": format!("{}/mcp", app.config.public_url),
    }))
    .into_response()
}

#[derive(Debug, Deserialize)]
pub struct Claim {
    room: String,
    tab_key: String,
}

/// "This tab is mine": the editor, signed in, hands its relay room to the
/// account, so the account's AI clients reach it at the fixed address.
pub async fn claim(
    State(app): State<AppState>,
    headers: HeaderMap,
    Json(c): Json<Claim>,
) -> Response {
    if !from_site(&app, &headers) {
        return (StatusCode::FORBIDDEN, "only the editor can claim a room").into_response();
    }
    let Some(account) = login::signed_in(&app, &headers).await else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    match app.rooms.claim(&c.room, &c.tab_key, &account.id) {
        Ok(()) => Json(json!({"ok": true, "mcp_url": format!("{}/mcp", app.config.public_url)}))
            .into_response(),
        Err(why) => (StatusCode::FORBIDDEN, why).into_response(),
    }
}
