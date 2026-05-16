// Rotas da API do agente Expectimax.
// Expõe endpoints para o agente executar passos, jogar partidas completas
// e consultar o status atual (métricas, profundidade de busca).

use axum::{
    extract::{State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::expectimax::{PlayHistoryEntry, StepResult};
use crate::state::AppState;

// ─── DTOs de requisição ───────────────────────────────────────────────────────

/// Corpo da requisição para executar um único passo do agente.
#[derive(Debug, Deserialize)]
pub struct StepRequest {
    /// Identificador da partida onde o agente deve jogar
    pub game_id: String,
    /// Se verdadeiro, o agente aprende durante o jogo (ignorado para Expectimax)
    #[allow(dead_code)]
    #[serde(default)]
    pub online_learn: bool,
}

// ─── DTOs de resposta ─────────────────────────────────────────────────────────

/// Status atual do agente Expectimax.
#[derive(Debug, Serialize)]
pub struct AgentStatusResponse {
    /// Tipo de agente (sempre "expectimax" neste backend)
    pub agent_type: String,
    /// Profundidade máxima da busca Expectimax
    pub search_depth: usize,
    /// Indica se há treinamento em andamento (sempre false para Expectimax)
    pub training: bool,
    /// Episódios treinados (sempre 0 para Expectimax — sem treinamento)
    pub total_trained_episodes: u64,
    /// Total de passos executados pelo agente
    pub total_steps: u64,
    /// Maior pontuação alcançada
    pub best_score: u32,
    /// Maior peça alcançada
    pub best_max_tile: u32,
}

/// Resposta de uma partida completa jogada pelo agente.
#[derive(Debug, Serialize)]
pub struct PlayResponse {
    pub history: Vec<PlayHistoryEntry>,
    pub final_score: u32,
    pub total_moves: usize,
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

/// GET /api/agent/status — Retorna o status e métricas atuais do agente.
pub async fn get_status(State(state): State<AppState>) -> impl IntoResponse {
    let agent = state.agent.read();
    let metrics = state.agent_metrics.read();

    Json(AgentStatusResponse {
        agent_type: "expectimax".to_string(),
        search_depth: agent.max_depth,
        training: false,
        total_trained_episodes: 0,
        total_steps: metrics.total_steps,
        best_score: metrics.best_score,
        best_max_tile: metrics.best_max_tile,
    })
}

/// POST /api/agent/step — O agente executa um único movimento na partida informada.
pub async fn ai_step(
    State(state): State<AppState>,
    Json(body): Json<StepRequest>,
) -> impl IntoResponse {
    // Computa a direção e a heurística esperada sob write lock do agente
    let (direction, expected_heuristic) = {
        let games = state.games.read();
        let game = match games.get(&body.game_id) {
            Some(g) => {
                if g.game_over || g.get_available_moves().is_empty() {
                    return (
                        StatusCode::OK,
                        Json(serde_json::json!({ "error": "Sem movimentos válidos", "game_over": true })),
                    )
                        .into_response();
                }
                g.clone()
            }
            None => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "error": "Partida não encontrada" })),
                )
                    .into_response();
            }
        };
        drop(games);

        let mut agent = state.agent.write();
        let bitboard = crate::expectimax::board_to_bitboard(&game.board);
        let (dir, heuristic) = agent.search.best_move(bitboard);
        if dir == -1 {
            return (
                StatusCode::OK,
                Json(serde_json::json!({ "error": "Sem movimentos válidos", "game_over": true })),
            )
                .into_response();
        }
        (dir as u8, heuristic)
    };

    // Aplica o movimento ao jogo sob um único write lock
    let result = {
        let mut games = state.games.write();
        match games.get_mut(&body.game_id) {
            Some(game) => {
                let (valid, score_gained) = game.do_move(direction);
                if !valid {
                    return (
                        StatusCode::OK,
                        Json(serde_json::json!({ "error": "Movimento inválido" })),
                    )
                        .into_response();
                }
                let game_state = game.get_state();
                StepResult {
                    action: direction,
                    action_name: crate::game::DIRECTION_NAMES[direction as usize].to_string(),
                    score_gained,
                    expected_heuristic,
                    state: game_state,
                }
            }
            None => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "error": "Partida não encontrada" })),
                )
                    .into_response();
            }
        }
    };

    // Atualiza métricas do agente
    {
        let mut metrics = state.agent_metrics.write();
        metrics.total_steps += 1;
    }

    // Retorna resultado compatível com a API Python
    let mut response = serde_json::to_value(&result).unwrap_or_default();
    response["game_id"] = serde_json::Value::String(body.game_id);
    response["q_values"] = serde_json::json!({
        "up": 0.0, "right": 0.0, "down": 0.0, "left": 0.0
    });
    response["active_model"] = serde_json::Value::String("expectimax".to_string());

    Json(response).into_response()
}

/// POST /api/agent/play — O agente joga uma partida completa e retorna o histórico.
pub async fn ai_play(State(state): State<AppState>) -> impl IntoResponse {
    // Joga a partida completa com o agente Expectimax
    let history = {
        let mut agent = state.agent.write();
        agent.ai_play_game()
    };

    let final_score = history.last().map(|h| h.score).unwrap_or(0);
    let max_tile = history.iter().filter_map(|h| h.max_tile).max().unwrap_or(0);
    let total_moves = history.len().saturating_sub(1);

    // Atualiza métricas globais do agente
    {
        let mut metrics = state.agent_metrics.write();
        metrics.total_games += 1;
        metrics.total_steps += total_moves as u64;
        if final_score > metrics.best_score {
            metrics.best_score = final_score;
        }
        if max_tile > metrics.best_max_tile {
            metrics.best_max_tile = max_tile;
        }
    }

    // Transmite atualização via WebSocket para o frontend
    state.ws_manager.broadcast(&serde_json::json!({
        "type": "play_complete",
        "final_score": final_score,
        "max_tile": max_tile,
        "total_moves": total_moves
    }));

    tracing::info!(
        "Partida do agente concluída: pontuação={}, maior_peça={}, movimentos={}",
        final_score,
        max_tile,
        total_moves
    );

    Json(PlayResponse {
        history,
        final_score,
        total_moves,
    })
}

/// GET /api/agent/metrics — Retorna as métricas acumuladas do agente.
pub async fn get_metrics(State(state): State<AppState>) -> impl IntoResponse {
    let metrics = state.agent_metrics.read().clone();
    Json(serde_json::json!({ "metrics": metrics }))
}

/// POST /api/agent/hint — Retorna avaliação Expectimax para os 4 movimentos possíveis.
pub async fn ai_hint(
    State(state): State<AppState>,
    Json(body): Json<StepRequest>,
) -> impl IntoResponse {
    let game = {
        let games = state.games.read();
        match games.get(&body.game_id) {
            Some(g) => g.clone(),
            None => {
                return (
                    StatusCode::NOT_FOUND,
                    Json(serde_json::json!({ "error": "Partida não encontrada" })),
                )
                    .into_response();
            }
        }
    };

    let hints = {
        let mut agent = state.agent.write();
        agent.get_hints(&game)
    };

    Json(hints).into_response()
}

// ─── Stubs de compatibilidade com a API Python ────────────────────────────────
// O Expectimax não suporta treinamento, mas estes endpoints mantêm compatibilidade
// com o frontend que foi projetado para o backend Python.

/// POST /api/agent/train — Stub: Expectimax não suporta treinamento.
pub async fn start_training() -> impl IntoResponse {
    Json(serde_json::json!({
        "error": "O agente Expectimax não requer treinamento. Use o backend Python para DQN."
    }))
}

/// POST /api/agent/stop — Stub: sem treinamento para parar.
pub async fn stop_training() -> impl IntoResponse {
    Json(serde_json::json!({ "status": "stopped" }))
}

/// GET /api/agent/models — Retorna um modelo fictício representando o agente Expectimax.
pub async fn list_models(State(state): State<AppState>) -> impl IntoResponse {
    let agent = state.agent.read();
    Json(serde_json::json!({
        "models": [{
            "name": "expectimax",
            "description": "Agente de busca Expectimax (sem treinamento necessário)",
            "agent_type": "expectimax",
            "is_active": true,
            "total_episodes": 0,
            "total_games_played": state.agent_metrics.read().total_games,
            "best_score": state.agent_metrics.read().best_score,
            "best_max_tile": state.agent_metrics.read().best_max_tile,
            "hyperparameters": {
                "max_depth": agent.max_depth
            },
            "training_history": []
        }]
    }))
}

/// Deserialização para criação de modelo (ignorado neste backend).
#[derive(Debug, Deserialize)]
pub struct ModelCreateRequest {
    pub name: String,
    #[allow(dead_code)]
    pub description: Option<String>,
    #[allow(dead_code)]
    pub agent_type: Option<String>,
    pub max_depth: Option<usize>,
}

/// POST /api/agent/models — Cria/atualiza a profundidade do agente Expectimax.
pub async fn create_model(
    State(state): State<AppState>,
    Json(body): Json<ModelCreateRequest>,
) -> impl IntoResponse {
    let depth = body.max_depth.unwrap_or(3);
    {
        let mut agent = state.agent.write();
        agent.max_depth = depth;
        agent.search.max_depth = depth;
    }

    tracing::info!("Agente Expectimax configurado com profundidade {}", depth);

    Json(serde_json::json!({
        "name": body.name,
        "agent_type": "expectimax",
        "is_active": true,
        "hyperparameters": { "max_depth": depth }
    }))
}

/// GET /api/agent/models/:name — Retorna informações do modelo ativo.
pub async fn get_model(State(state): State<AppState>) -> impl IntoResponse {
    let agent = state.agent.read();
    let metrics = state.agent_metrics.read();
    Json(serde_json::json!({
        "name": "expectimax",
        "agent_type": "expectimax",
        "is_active": true,
        "total_games_played": metrics.total_games,
        "best_score": metrics.best_score,
        "best_max_tile": metrics.best_max_tile,
        "hyperparameters": { "max_depth": agent.max_depth },
        "training_history": []
    }))
}

/// POST /api/agent/models/:name/select — Stub de compatibilidade (só há um modelo).
pub async fn select_model() -> impl IntoResponse {
    Json(serde_json::json!({
        "name": "expectimax",
        "agent_type": "expectimax",
        "is_active": true
    }))
}
