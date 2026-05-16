// Módulo de banco de dados.
// Gerencia a conexão com MySQL e os modelos para registros de jogo,
// sessões de treinamento e placar de líderes.
//
// NOTA sobre query_as! (verificação em tempo de compilação):
// Para usar macros sqlx como `query_as!` sem DATABASE_URL no ambiente de build,
// é necessário rodar `sqlx-cli prepare` e versionar o arquivo `sqlx-data.json`.
// Como este projeto roda sem banco (DATABASE_URL opcional), mantemos as queries
// dinâmicas (`query` + mapeamento manual) para não quebrar builds sem DB.
// Quando houver `sqlx-data.json`, as queries abaixo podem ser migradas para
// `query_as!(GameRecord, "SELECT ...")` com garantias em tempo de compilação.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::mysql::MySqlPool;

/// Inicializa o pool de conexões MySQL a partir da URL de ambiente.
/// Retorna None se DATABASE_URL não estiver definida ou a conexão falhar.
pub async fn create_pool() -> Option<MySqlPool> {
    let url = std::env::var("DATABASE_URL").ok()?;
    match MySqlPool::connect(&url).await {
        Ok(pool) => {
            tracing::info!("Banco de dados conectado com sucesso");
            Some(pool)
        }
        Err(e) => {
            tracing::warn!("Banco de dados indisponível, executando sem persistência: {}", e);
            None
        }
    }
}

/// Cria as tabelas necessárias no banco de dados se ainda não existirem.
pub async fn init_db(pool: &MySqlPool) -> Result<(), sqlx::Error> {
    // Tabela de sessões de treinamento DQN
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS training_sessions (
            id INT AUTO_INCREMENT PRIMARY KEY,
            started_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            finished_at DATETIME,
            total_episodes INT NOT NULL,
            completed_episodes INT DEFAULT 0,
            final_epsilon FLOAT,
            best_score INT DEFAULT 0,
            best_max_tile INT DEFAULT 0,
            avg_score FLOAT DEFAULT 0,
            avg_loss FLOAT DEFAULT 0,
            status VARCHAR(20) DEFAULT 'running'
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Tabela de registros de partidas jogadas
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS game_records (
            id INT AUTO_INCREMENT PRIMARY KEY,
            played_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            player_type VARCHAR(10) NOT NULL,
            score INT NOT NULL,
            max_tile INT NOT NULL,
            total_moves INT NOT NULL,
            training_session_id INT
        )
        "#,
    )
    .execute(pool)
    .await?;

    // Tabela de placar de líderes
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS leaderboard (
            id INT AUTO_INCREMENT PRIMARY KEY,
            player_name VARCHAR(100) DEFAULT 'Anonymous',
            player_type VARCHAR(10) NOT NULL,
            score INT NOT NULL,
            max_tile INT NOT NULL,
            achieved_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await?;

    tracing::info!("Tabelas do banco de dados inicializadas");
    Ok(())
}

// ─── Modelos de resposta ──────────────────────────────────────────────────────

/// Registro de uma partida jogada (humano ou IA).
#[derive(Debug, Serialize)]
pub struct GameRecord {
    pub id: i64,
    pub played_at: Option<DateTime<Utc>>,
    pub player_type: String,
    pub score: i64,
    pub max_tile: i64,
    pub total_moves: i64,
    pub training_session_id: Option<i64>,
}

/// Entrada no placar de líderes.
#[derive(Debug, Serialize)]
pub struct LeaderboardEntry {
    pub id: i64,
    pub player_name: String,
    pub player_type: String,
    pub score: i64,
    pub max_tile: i64,
    pub achieved_at: Option<DateTime<Utc>>,
}

// ─── Operações no banco ───────────────────────────────────────────────────────

/// Salva um registro de partida no banco de dados.
pub async fn save_game_record(
    pool: &MySqlPool,
    player_type: &str,
    score: i32,
    max_tile: i32,
    total_moves: i32,
    training_session_id: Option<i32>,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO game_records (player_type, score, max_tile, total_moves, training_session_id) VALUES (?, ?, ?, ?, ?)"
    )
    .bind(player_type)
    .bind(score)
    .bind(max_tile)
    .bind(total_moves)
    .bind(training_session_id)
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

/// Busca os registros de partidas mais recentes, com filtro opcional por tipo de jogador.
pub async fn get_game_records(
    pool: &MySqlPool,
    limit: i64,
    player_type: Option<&str>,
) -> Result<Vec<GameRecord>, sqlx::Error> {
    use sqlx::Row;

    let rows = if let Some(pt) = player_type {
        sqlx::query(
            "SELECT id, played_at, player_type, score, max_tile, total_moves, training_session_id FROM game_records WHERE player_type = ? ORDER BY played_at DESC LIMIT ?"
        )
        .bind(pt)
        .bind(limit)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query(
            "SELECT id, played_at, player_type, score, max_tile, total_moves, training_session_id FROM game_records ORDER BY played_at DESC LIMIT ?"
        )
        .bind(limit)
        .fetch_all(pool)
        .await?
    };

    let records = rows.into_iter().map(|row| GameRecord {
        id: row.get("id"),
        played_at: row.get("played_at"),
        player_type: row.get("player_type"),
        score: row.get("score"),
        max_tile: row.get("max_tile"),
        total_moves: row.get("total_moves"),
        training_session_id: row.get("training_session_id"),
    }).collect();

    Ok(records)
}

/// Adiciona uma entrada ao placar de líderes.
pub async fn add_leaderboard_entry(
    pool: &MySqlPool,
    player_name: &str,
    player_type: &str,
    score: i32,
    max_tile: i32,
) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        "INSERT INTO leaderboard (player_name, player_type, score, max_tile) VALUES (?, ?, ?, ?)"
    )
    .bind(player_name)
    .bind(player_type)
    .bind(score)
    .bind(max_tile)
    .execute(pool)
    .await?;

    Ok(result.last_insert_id())
}

/// Busca as entradas do placar ordenadas por maior pontuação.
pub async fn get_leaderboard(
    pool: &MySqlPool,
    limit: i64,
) -> Result<Vec<LeaderboardEntry>, sqlx::Error> {
    use sqlx::Row;

    let rows = sqlx::query(
        "SELECT id, player_name, player_type, score, max_tile, achieved_at FROM leaderboard ORDER BY score DESC LIMIT ?"
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    let entries = rows.into_iter().map(|row| LeaderboardEntry {
        id: row.get("id"),
        player_name: row.get("player_name"),
        player_type: row.get("player_type"),
        score: row.get("score"),
        max_tile: row.get("max_tile"),
        achieved_at: row.get("achieved_at"),
    }).collect();

    Ok(entries)
}

// ─── DTOs de requisição da API ────────────────────────────────────────────────

/// DTO para salvar um registro de partida via API.
#[derive(Debug, Deserialize)]
pub struct SaveGameRecordRequest {
    pub player_type: Option<String>,
    pub score: Option<i32>,
    pub max_tile: Option<i32>,
    pub total_moves: Option<i32>,
    pub training_session_id: Option<i32>,
}

/// DTO para adicionar entrada ao placar via API.
#[derive(Debug, Deserialize)]
pub struct AddLeaderboardRequest {
    pub player_name: Option<String>,
    pub player_type: Option<String>,
    pub score: Option<i32>,
    pub max_tile: Option<i32>,
}
