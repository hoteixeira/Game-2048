pub mod db;
pub mod expectimax;
pub mod game;
pub mod routes;
pub mod state;
pub mod ws;

use axum::{
    extract::{
        ws::{WebSocket, WebSocketUpgrade},
        Path, State,
    },
    http::{HeaderValue, Method},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use state::AppState;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};

// ─── Handler de WebSocket ─────────────────────────────────────────────────────

/// GET /ws/training — Endpoint WebSocket para streaming de atualizações em tempo real.
/// Registra o cliente no WsManager e delega o gerenciamento da conexão.
pub async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

/// Função interna que registra a conexão WebSocket no gerenciador.
pub async fn handle_ws(socket: WebSocket, state: AppState) {
    tracing::debug!("Novo cliente WebSocket conectado");
    state.ws_manager.register(socket);
}

// ─── Health check ─────────────────────────────────────────────────────────────

/// GET /api/health — Verifica se o servidor está em execução.
pub async fn health() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "ok",
        "backend": "rust",
        "version": "2.0.0"
    }))
}

// ─── Configuração do roteador ─────────────────────────────────────────────────

/// Constrói o roteador Axum com todas as rotas da API.
pub fn build_router(state: AppState) -> Router {
    let cors = if let Ok(origins_str) = std::env::var("ALLOWED_ORIGINS") {
        let origins_str = origins_str.trim();
        if !origins_str.is_empty() {
            let origins: Vec<HeaderValue> = origins_str
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .map(|s| {
                    HeaderValue::from_str(s).expect("ALLOWED_ORIGINS contém valor inválido")
                })
                .collect();
            tracing::info!("CORS configurado com origins: {:?}", origins);
            CorsLayer::new()
                .allow_origin(AllowOrigin::list(origins))
                .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
                .allow_headers(Any)
        } else {
            tracing::warn!("PERIGO: ALLOWED_ORIGINS vazio. CORS está permissivo (Any). NÃO USE EM PRODUÇÃO!");
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
                .allow_headers(Any)
                .allow_credentials(false)
        }
    } else {
        tracing::warn!("PERIGO: ALLOWED_ORIGINS não definido. CORS está permissivo (Any). NÃO USE EM PRODUÇÃO!");
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET, Method::POST, Method::DELETE, Method::OPTIONS])
            .allow_headers(Any)
            .allow_credentials(false)
    };

    Router::new()
        // ── Saúde ──────────────────────────────────────────────────────────────
        .route("/api/health", get(health))

        // ── Jogo ───────────────────────────────────────────────────────────────
        .route("/api/game/new", post(routes::game::new_game))
        .route("/api/game/move", post(routes::game::make_move))
        .route("/api/game/state/:game_id", get(routes::game::get_state))

        // ── Agente ─────────────────────────────────────────────────────────────
        .route("/api/agent/status", get(routes::agent::get_status))
        .route("/api/agent/step", post(routes::agent::ai_step))
        .route("/api/agent/play", post(routes::agent::ai_play))
        .route("/api/agent/metrics", get(routes::agent::get_metrics))
        .route("/api/agent/hint", post(routes::agent::ai_hint))
        .route("/api/agent/train", post(routes::agent::start_training))
        .route("/api/agent/stop", post(routes::agent::stop_training))

        // ── Modelos (compatibilidade com frontend Python) ───────────────────────
        .route("/api/agent/models", get(routes::agent::list_models))
        .route("/api/agent/models", post(routes::agent::create_model))
        .route(
            "/api/agent/models/:name",
            get(|State(s): State<AppState>, Path(_): Path<String>| async move {
                routes::agent::get_model(State(s)).await
            }),
        )
        .route(
            "/api/agent/models/:name/select",
            post(|Path(_): Path<String>| async move { routes::agent::select_model().await }),
        )
        .route(
            "/api/agent/models/:name",
            delete(|Path(_): Path<String>| async move {
                Json(serde_json::json!({ "status": "deleted" }))
            }),
        )
        .route(
            "/api/agent/models/save",
            post(|| async move { Json(serde_json::json!({ "status": "saved" })) }),
        )

        // ── Banco de dados ──────────────────────────────────────────────────────
        .route("/api/db/game-record", post(routes::db::save_game_record))
        .route("/api/db/game-records", get(routes::db::get_game_records))
        .route("/api/db/leaderboard", post(routes::db::add_leaderboard_entry))
        .route("/api/db/leaderboard", get(routes::db::get_leaderboard))
        .route("/api/db/training-sessions", get(routes::db::get_training_sessions))

        // ── WebSocket ───────────────────────────────────────────────────────────
        .route("/ws/training", get(ws_handler))

        // Aplica CORS e injeta o estado global em todos os handlers
        .layer(cors)
        .with_state(state)
}
