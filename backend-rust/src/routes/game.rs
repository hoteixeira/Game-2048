// Rotas da API do jogo 2048.
// Implementa criação de partidas, execução de movimentos e consulta de estado.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::game::Game2048;
use crate::state::AppState;

// ─── DTOs de requisição ───────────────────────────────────────────────────────

/// Corpo da requisição para executar um movimento.
#[derive(Debug, Deserialize)]
pub struct MoveRequest {
    /// Identificador da partida
    pub game_id: String,
    /// Direção do movimento: 0=cima, 1=direita, 2=baixo, 3=esquerda
    pub direction: u8,
}

// ─── DTOs de resposta ─────────────────────────────────────────────────────────

/// Resposta de erro genérica da API.
#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

/// Resposta de um novo jogo criado.
#[derive(Serialize)]
pub struct NewGameResponse {
    pub game_id: String,
    #[serde(flatten)]
    pub state: crate::game::GameState,
}

/// Resposta após executar um movimento.
#[derive(Serialize)]
pub struct MoveResponse {
    pub game_id: String,
    pub valid_move: bool,
    pub score_gained: u32,
    #[serde(flatten)]
    pub state: crate::game::GameState,
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

/// POST /api/game/new — Cria uma nova partida e retorna o estado inicial.
pub async fn new_game(State(state): State<AppState>) -> impl IntoResponse {
    let game_id = Uuid::new_v4().to_string();
    let game = Game2048::new();
    let game_state = game.get_state();

    // Armazena a nova partida no mapa de jogos ativos
    state.games.write().insert(game_id.clone(), game);

    tracing::debug!("Nova partida criada: {}", game_id);

    Json(NewGameResponse {
        game_id,
        state: game_state,
    })
}

/// POST /api/game/move — Executa um movimento em uma partida existente.
pub async fn make_move(
    State(state): State<AppState>,
    Json(body): Json<MoveRequest>,
) -> impl IntoResponse {
    let mut games = state.games.write();

    // Verifica se a partida existe
    let game = match games.get_mut(&body.game_id) {
        Some(g) => g,
        None => {
            return (
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({ "error": "Partida não encontrada" })),
            )
                .into_response();
        }
    };

    // Executa o movimento e obtém o resultado
    let (valid, score_gained) = game.do_move(body.direction);
    let game_state = game.get_state();

    tracing::debug!(
        "Movimento {} na partida {} - válido: {}, pontos: {}",
        body.direction,
        body.game_id,
        valid,
        score_gained
    );

    Json(MoveResponse {
        game_id: body.game_id,
        valid_move: valid,
        score_gained,
        state: game_state,
    })
    .into_response()
}

/// GET /api/game/state/:game_id — Retorna o estado atual de uma partida.
pub async fn get_state(
    State(state): State<AppState>,
    Path(game_id): Path<String>,
) -> impl IntoResponse {
    let games = state.games.read();

    match games.get(&game_id) {
        Some(game) => {
            let game_state = game.get_state();
            Json(NewGameResponse {
                game_id,
                state: game_state,
            })
            .into_response()
        }
        None => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "Partida não encontrada".to_string(),
            }),
        )
            .into_response(),
    }
}
