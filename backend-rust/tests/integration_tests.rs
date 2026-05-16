use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;

use backend_2048::state::AppState;
use backend_2048::build_router;

fn setup() -> axum::Router {
    let state = AppState::new(2, None);
    build_router(state)
}

#[tokio::test]
async fn test_health_returns_ok() {
    let app = setup();
    let response = app
        .oneshot(Request::builder().uri("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["backend"], "rust");
}

#[tokio::test]
async fn test_new_game_returns_uuid() {
    let app = setup();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/game/new")
                .method("POST")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["game_id"].as_str().unwrap().len() > 0);
    assert!(json["board"].is_array());
}

#[tokio::test]
async fn test_move_valid_updates_state() {
    let app = setup();

    // Cria um jogo
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/game/new")
                .method("POST")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let game_id = json["game_id"].as_str().unwrap().to_string();

    // Executa um movimento
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/game/move")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "game_id": game_id, "direction": 3 }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["game_id"], game_id);
    assert!(json["valid_move"].is_boolean());
}

#[tokio::test]
async fn test_move_invalid_game_id_returns_404() {
    let app = setup();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/game/move")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({ "game_id": "invalid-id", "direction": 3 }).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_agent_status_returns_expectimax_info() {
    let app = setup();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/agent/status")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["agent_type"], "expectimax");
    assert!(json["search_depth"].is_number());
}

#[tokio::test]
async fn test_agent_play_returns_completed_game_history() {
    let app = setup();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/agent/play")
                .method("POST")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["history"].is_array());
    assert!(json["history"].as_array().unwrap().len() > 0);
    assert!(json["final_score"].is_number());
    assert!(json["total_moves"].is_number());
}

#[tokio::test]
async fn test_agent_step_valid_game_id() {
    let app = setup();

    // Cria um jogo
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/game/new")
                .method("POST")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let game_id = json["game_id"].as_str().unwrap().to_string();

    // Executa um passo do agente
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/agent/step")
                .method("POST")
                .header("content-type", "application/json")
                .body(Body::from(json!({ "game_id": game_id }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["action"].is_number() || json["error"].is_string() || json["game_over"].is_boolean());
}

#[tokio::test]
async fn test_agent_metrics_returns_metrics() {
    let app = setup();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/agent/metrics")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["metrics"].is_object());
}

#[tokio::test]
async fn test_agent_models_returns_expectimax_model() {
    let app = setup();
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/agent/models")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(json["models"].is_array());
    let models = json["models"].as_array().unwrap();
    assert_eq!(models.len(), 1);
    assert_eq!(models[0]["name"], "expectimax");
}
