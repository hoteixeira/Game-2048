// Módulo de gerenciamento de conexões WebSocket.
// Mantém uma lista de conexões ativas e permite broadcast de atualizações
// de treinamento para todos os clientes conectados.

use axum::extract::ws::{Message, WebSocket};
use futures_util::SinkExt;
use parking_lot::Mutex;
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::mpsc;

/// Representa um canal de envio para um cliente WebSocket conectado.
pub type WsSender = mpsc::UnboundedSender<Message>;

/// Gerenciador de conexões WebSocket compartilhado entre handlers.
#[derive(Default, Clone)]
pub struct WsManager {
    /// Lista de canais de envio para cada cliente conectado
    senders: Arc<Mutex<Vec<WsSender>>>,
}

impl WsManager {
    /// Cria um novo gerenciador vazio.
    pub fn new() -> Self {
        WsManager {
            senders: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Registra uma nova conexão WebSocket e inicia o loop de envio.
    /// O WebSocket é processado em uma tarefa separada para não bloquear o handler.
    pub fn register(&self, socket: WebSocket) {
        let (tx, mut rx) = mpsc::unbounded_channel::<Message>();
        self.senders.lock().push(tx);

        let senders = self.senders.clone();

        // Tarefa assíncrona que gerencia o envio e recebimento para este cliente
        tokio::spawn(async move {
            use futures_util::StreamExt;
            let (mut sink, mut stream) = socket.split();

            // Loop principal: envia mensagens da fila ou recebe pings do cliente
            loop {
                tokio::select! {
                    // Mensagem a enviar para o cliente
                    msg = rx.recv() => {
                        match msg {
                            Some(m) => {
                                if sink.send(m).await.is_err() {
                                    break; // cliente desconectou
                                }
                            }
                            None => break, // canal fechado
                        }
                    }
                    // Mensagem recebida do cliente (ping/pong)
                    incoming = stream.next() => {
                        match incoming {
                            Some(Ok(Message::Text(t))) if t == "ping" && sink.send(Message::Text("pong".into())).await.is_err() => {
                                break;
                            }
                            Some(Ok(Message::Close(_))) | None => break,
                            _ => {}
                        }
                    }
                }
            }

            // Remove este cliente da lista de conexões ativas ao desconectar
            tracing::debug!("Cliente WebSocket desconectado");
            let mut locked = senders.lock();
            locked.retain(|s| !s.is_closed());
        });
    }

    /// Envia uma mensagem JSON para todos os clientes conectados.
    /// Remove automaticamente os clientes com canais fechados.
    pub fn broadcast(&self, data: &Value) {
        let msg = Message::Text(data.to_string());
        let mut senders = self.senders.lock();
        senders.retain(|s| {
            if s.is_closed() {
                return false;
            }
            s.send(msg.clone()).is_ok()
        });
    }
}
