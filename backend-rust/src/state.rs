// Módulo de estado global da aplicação.
// Define as estruturas compartilhadas entre handlers: jogos ativos,
// agente Expectimax, gerenciador WebSocket e pool do banco de dados.

use parking_lot::RwLock;
use sqlx::mysql::MySqlPool;
use std::collections::HashMap;
use std::sync::Arc;

use crate::expectimax::ExpectimaxAgent;
use crate::game::Game2048;
use crate::ws::WsManager;

/// Estado global compartilhado via Arc entre todas as requisições.
#[derive(Clone)]
pub struct AppState {
    /// Mapa de jogos ativos: game_id → Game2048
    pub games: Arc<RwLock<HashMap<String, Game2048>>>,
    /// Agente Expectimax compartilhado (protegido por mutex para acesso concorrente)
    pub agent: Arc<RwLock<ExpectimaxAgent>>,
    /// Gerenciador de conexões WebSocket para broadcast de atualizações
    pub ws_manager: WsManager,
    /// Pool de conexões com o banco de dados (None se banco indisponível)
    pub db: Option<MySqlPool>,
    /// Métricas de passos do agente (contagem de jogadas, histórico de partidas)
    pub agent_metrics: Arc<RwLock<AgentMetrics>>,
}

/// Métricas acumuladas do agente Expectimax.
#[derive(Debug, Default, Clone, serde::Serialize)]
pub struct AgentMetrics {
    /// Número total de passos executados pelo agente
    pub total_steps: u64,
    /// Número de partidas completas jogadas pelo agente
    pub total_games: u64,
    /// Maior pontuação alcançada pelo agente
    pub best_score: u32,
    /// Maior peça alcançada pelo agente
    pub best_max_tile: u32,
}

impl AppState {
    /// Cria um novo estado global com o agente Expectimax e pool do banco.
    pub fn new(max_depth: usize, db: Option<MySqlPool>) -> Self {
        AppState {
            games: Arc::new(RwLock::new(HashMap::new())),
            agent: Arc::new(RwLock::new(ExpectimaxAgent::new(max_depth))),
            ws_manager: WsManager::new(),
            db,
            agent_metrics: Arc::new(RwLock::new(AgentMetrics::default())),
        }
    }
}
