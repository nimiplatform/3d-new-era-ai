//! "Let me know": who wants to use the editor's assistant on the project's
//! own credits, which do not exist yet.
//!
//! The assistant panel opens this page. It asks for sign-in (the email is the
//! account's) and notes the interest once per account. Nothing is sold or
//! promised: this is the demand test of stage 1 of the built-in AI plan, and
//! the count says whether stage 2 is worth the work.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use sqlx::PgPool;

use crate::AppState;
use crate::login;
use crate::pages::{Lang, escape, page};

/// `GET /interest/ai`: notes the account's interest and confirms it.
pub async fn ai(State(app): State<AppState>, headers: HeaderMap) -> Response {
    let lang = Lang::of(&headers);
    let Some(account) = login::signed_in(&app, &headers).await else {
        return Redirect::to("/login?return_to=/interest/ai").into_response();
    };
    if record(&app.db, &account.id).await.is_err() {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    let body = format!(
        "<h1>{title}</h1>\n<p>{said}</p>\n<p class=\"muted\">{email}</p>",
        title = lang.pick("Anotado", "Noted"),
        said = lang.pick(
            "Avisamos neste e-mail quando der para usar o assistente com créditos do 3D New Era. Nada foi cobrado, e nada será sem você escolher.",
            "We will write to this address when the assistant can run on 3D New Era credits. Nothing was charged, and nothing will be unless you choose to."
        ),
        email = escape(&account.email),
    );
    page(lang, lang.pick("Anotado", "Noted"), &body).into_response()
}

/// Notes the account, once.
pub async fn record(db: &PgPool, account_id: &str) -> sqlx::Result<()> {
    sqlx::query("insert into hosted_interest (account_id) values ($1) on conflict do nothing")
        .bind(account_id)
        .execute(db)
        .await?;
    Ok(())
}

/// How many accounts asked to be told.
pub async fn count(db: &PgPool) -> sqlx::Result<i64> {
    sqlx::query_scalar("select count(*) from hosted_interest")
        .fetch_one(db)
        .await
}
