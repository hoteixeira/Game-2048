// Ponto de entrada do backend Rust do 2048 RL.
// Configura o servidor Axum com CORS, rotas da API REST e WebSocket.
// Este backend implementa o agente Expectimax em Rust puro, sem PyTorch.

use backend_2048::{build_router, db, state::AppState};
use dotenvy::dotenv;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

// ─── Ponto de entrada principal ───────────────────────────────────────────────

#[tokio::main]
async fn main() {
    // Carrega variáveis de ambiente do arquivo .env (se existir)
    let _ = dotenv();

    // Inicializa o sistema de logging com filtro por variável de ambiente
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend_2048=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Iniciando backend Rust do 2048 RL v2");

    // Conecta ao banco de dados (opcional — continua sem banco se indisponível)
    let db_pool = db::create_pool().await;
    if let Some(ref pool) = db_pool {
        if let Err(e) = db::init_db(pool).await {
            tracing::warn!("Falha ao inicializar tabelas do banco: {}", e);
        }
    }

    // Obtém a profundidade de busca da variável de ambiente (padrão: 3)
    let max_depth: usize = std::env::var("EXPECTIMAX_DEPTH")
        .unwrap_or_else(|_| "3".to_string())
        .parse()
        .unwrap_or(3);

    tracing::info!("Agente Expectimax configurado com profundidade {}", max_depth);

    // Cria o estado global da aplicação
    let state = AppState::new(max_depth, db_pool);

    // Monta o roteador com todas as rotas e middlewares
    let app = build_router(state);

    // Obtém a porta do ambiente (padrão: 8000)
    let port = std::env::var("PORT").unwrap_or_else(|_| "8000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    tracing::info!("Servidor escutando em http://{}", addr);

    // Inicia o servidor HTTP
    let listener = match tokio::net::TcpListener::bind(&addr).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("Falha ao iniciar listener TCP em {}: {}", addr, e);
            return;
        }
    };

    tracing::info!("Servidor iniciado em http://{}", addr);

    let server = axum::serve(listener, app);

    tokio::select! {
        result = server => {
            if let Err(e) = result {
                tracing::error!("Falha no servidor Axum: {}", e);
            }
        }
        _ = tokio::signal::ctrl_c() => {
            tracing::info!("Sinal de interrupção recebido. Encerrando servidor...");
        }
    }
}
