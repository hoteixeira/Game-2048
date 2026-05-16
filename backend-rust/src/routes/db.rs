// Rotas de banco de dados: registros de partidas, placar de líderes e sessões de treinamento.
// Quando o banco não está disponível, retorna listas vazias em vez de erros.

use axum::{
    extract::{Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;

use crate::db;
use crate::state::AppState;

// ─── DTOs de query string ─────────────────────────────────────────────────────

/// Parâmetros de query para listar registros de partidas.
#[derive(Debug, Deserialize)]
pub struct GameRecordsQuery {
    /// Número máximo de registros a retornar
    #[serde(default = "default_limit")]
    pub limit: i64,
    /// Filtro por tipo de jogador ("human" ou "ai")
    pub player_type: Option<String>,
}

/// Parâmetros de query para o placar de líderes.
#[derive(Debug, Deserialize)]
pub struct LeaderboardQuery {
    /// Número máximo de entradas a retornar
    #[serde(default = "default_leaderboard_limit")]
    pub limit: i64,
}

/// Valor padrão para limite de registros de partidas.
fn default_limit() -> i64 {
    20
}

/// Valor padrão para limite do placar.
fn default_leaderboard_limit() -> i64 {
    10
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

/// POST /api/db/game-record — Salva um registro de partida no banco de dados.
pub async fn save_game_record(
    State(state): State<AppState>,
    Json(body): Json<db::SaveGameRecordRequest>,
) -> impl IntoResponse {
    // Se o banco não está disponível, retorna sucesso simulado
    let pool = match &state.db {
        Some(p) => p,
        None => {
            return Json(serde_json::json!({ "id": null, "status": "sem banco disponível" }));
        }
    };

    match db::save_game_record(
        pool,
        body.player_type.as_deref().unwrap_or("human"),
        body.score.unwrap_or(0),
        body.max_tile.unwrap_or(0),
        body.total_moves.unwrap_or(0),
        body.training_session_id,
    )
    .await
    {
        Ok(id) => Json(serde_json::json!({ "id": id, "status": "salvo" })),
        Err(e) => {
            tracing::error!("Erro ao salvar registro de partida: {}", e);
            Json(serde_json::json!({ "error": e.to_string() }))
        }
    }
}

/// GET /api/db/game-records — Retorna o histórico de partidas.
pub async fn get_game_records(
    State(state): State<AppState>,
    Query(params): Query<GameRecordsQuery>,
) -> impl IntoResponse {
    let pool = match &state.db {
        Some(p) => p,
        None => return Json(serde_json::json!([])),
    };

    match db::get_game_records(pool, params.limit, params.player_type.as_deref()).await {
        Ok(records) => Json(serde_json::to_value(records).unwrap_or_default()),
        Err(e) => {
            tracing::error!("Erro ao buscar registros de partidas: {}", e);
            Json(serde_json::json!([]))
        }
    }
}

/// POST /api/db/leaderboard — Adiciona uma entrada ao placar de líderes.
pub async fn add_leaderboard_entry(
    State(state): State<AppState>,
    Json(body): Json<db::AddLeaderboardRequest>,
) -> impl IntoResponse {
    let pool = match &state.db {
        Some(p) => p,
        None => {
            return Json(serde_json::json!({ "id": null, "status": "sem banco disponível" }));
        }
    };

    match db::add_leaderboard_entry(
        pool,
        body.player_name.as_deref().unwrap_or("Anônimo"),
        body.player_type.as_deref().unwrap_or("human"),
        body.score.unwrap_or(0),
        body.max_tile.unwrap_or(0),
    )
    .await
    {
        Ok(id) => Json(serde_json::json!({ "id": id, "status": "salvo" })),
        Err(e) => {
            tracing::error!("Erro ao adicionar ao placar: {}", e);
            Json(serde_json::json!({ "error": e.to_string() }))
        }
    }
}

/// GET /api/db/leaderboard — Retorna o placar de líderes ordenado por pontuação.
pub async fn get_leaderboard(
    State(state): State<AppState>,
    Query(params): Query<LeaderboardQuery>,
) -> impl IntoResponse {
    let pool = match &state.db {
        Some(p) => p,
        None => return Json(serde_json::json!([])),
    };

    match db::get_leaderboard(pool, params.limit).await {
        Ok(entries) => Json(serde_json::to_value(entries).unwrap_or_default()),
        Err(e) => {
            tracing::error!("Erro ao buscar placar: {}", e);
            Json(serde_json::json!([]))
        }
    }
}

/// GET /api/db/training-sessions — Retorna sessões de treinamento (stub para compatibilidade).
/// Este backend não faz treinamento, mas mantém o endpoint para compatibilidade com o frontend.
pub async fn get_training_sessions() -> impl IntoResponse {
    Json(serde_json::json!([]))
}
