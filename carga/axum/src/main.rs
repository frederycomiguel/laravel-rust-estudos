use axum::{
    body::Bytes,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, FromRow, PgPool};
use std::env;

#[derive(Serialize, FromRow)]
struct Member {
    id: i64,
    name: String,
    email: String,
    created_at: String,
    updated_at: String,
}

const COLS: &str = "id, name, email, \
    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"') AS created_at, \
    to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"') AS updated_at";

fn erro(status: StatusCode, msg: &str) -> Response {
    (status, Json(json!({ "message": msg }))).into_response()
}

fn erro_db(e: sqlx::Error) -> Response {
    if let sqlx::Error::Database(d) = &e {
        if d.is_unique_violation() {
            return erro(StatusCode::CONFLICT, "email já cadastrado");
        }
    }
    erro(StatusCode::INTERNAL_SERVER_ERROR, "erro interno")
}

async fn listar(State(pool): State<PgPool>) -> Response {
    let sql = format!("SELECT {COLS} FROM members ORDER BY id DESC LIMIT 50");
    match sqlx::query_as::<_, Member>(&sql).fetch_all(&pool).await {
        Ok(v) => Json(v).into_response(),
        Err(e) => erro_db(e),
    }
}

async fn buscar(State(pool): State<PgPool>, Path(id): Path<String>) -> Response {
    let Ok(id) = id.parse::<i64>() else {
        return erro(StatusCode::BAD_REQUEST, "id inválido");
    };
    let sql = format!("SELECT {COLS} FROM members WHERE id = $1");
    match sqlx::query_as::<_, Member>(&sql).bind(id).fetch_optional(&pool).await {
        Ok(Some(m)) => Json(m).into_response(),
        Ok(None) => erro(StatusCode::NOT_FOUND, "não encontrado"),
        Err(e) => erro_db(e),
    }
}

fn email_valido(e: &str) -> bool {
    if e.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    let Some((local, dominio)) = e.split_once('@') else {
        return false;
    };
    if local.is_empty() || dominio.contains('@') || local.len() > 64 {
        return false;
    }
    let partes: Vec<&str> = dominio.split('.').collect();
    partes.len() >= 2 && partes.iter().all(|p| !p.is_empty())
}

fn campo<'a>(v: &'a Value, nome: &str) -> Result<&'a str, String> {
    match v.get(nome) {
        None | Some(Value::Null) => Err(format!("O campo {nome} é obrigatório.")),
        Some(Value::String(s)) if s.is_empty() => Err(format!("O campo {nome} é obrigatório.")),
        Some(Value::String(s)) if s.chars().count() > 255 => {
            Err(format!("O campo {nome} deve ter no máximo 255 caracteres."))
        }
        Some(Value::String(s)) => Ok(s),
        Some(_) => Err(format!("O campo {nome} deve ser uma string.")),
    }
}

async fn criar(State(pool): State<PgPool>, body: Bytes) -> Response {
    let Ok(v) = serde_json::from_slice::<Value>(&body) else {
        return erro(StatusCode::BAD_REQUEST, "corpo não é JSON válido");
    };
    let (name, email) = match (campo(&v, "name"), campo(&v, "email")) {
        (Err(m), _) | (_, Err(m)) => return erro(StatusCode::UNPROCESSABLE_ENTITY, &m),
        (Ok(n), Ok(e)) => (n, e),
    };
    if !email_valido(email) {
        return erro(StatusCode::UNPROCESSABLE_ENTITY, "O campo email deve ser um e-mail válido.");
    }
    let sql = format!("INSERT INTO members (name, email) VALUES ($1, $2) RETURNING {COLS}");
    match sqlx::query_as::<_, Member>(&sql).bind(name).bind(email).fetch_one(&pool).await {
        Ok(m) => (StatusCode::CREATED, Json(m)).into_response(),
        Err(e) => erro_db(e),
    }
}

async fn nao_encontrado() -> Response {
    erro(StatusCode::NOT_FOUND, "rota não encontrada")
}

fn main() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .expect("runtime");
    if let Err(e) = rt.block_on(run()) {
        eprintln!("erro fatal: {e}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error>> {
    let url = env::var("DATABASE_URL")?;
    let max: u32 = env::var("DB_MAX_CONNECTIONS").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    let port = env::var("PORT").unwrap_or_else(|_| "8000".into());
    let pool = PgPoolOptions::new().max_connections(max).connect_lazy(&url)?;

    let app = Router::new()
        .route("/api/members", get(listar).post(criar))
        .route("/api/members/{id}", get(buscar))
        .fallback(nao_encontrado)
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
