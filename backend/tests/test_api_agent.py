import uuid


def test_agent_status(client):
    response = client.get("/api/agent/status")
    assert response.status_code == 200
    data = response.json()
    assert data["agent_type"] == "expectimax"
    assert "active_model" in data


def test_agent_train_stub(client):
    response = client.post("/api/agent/train", json={"num_episodes": 10})
    assert response.status_code == 200
    assert "message" in response.json()


def test_agent_models_create_list_select_delete(client):
    # Create
    response = client.post("/api/agent/models", json={
        "name": "test-model",
        "description": "Test model",
        "agent_type": "expectimax",
        "max_depth": 3,
    })
    assert response.status_code == 200
    data = response.json()
    assert data["name"] == "test-model"
    assert data["agent_type"] == "expectimax"

    # List
    response = client.get("/api/agent/models")
    assert response.status_code == 200
    models = response.json()["models"]
    assert any(m["name"] == "test-model" for m in models)

    # Get
    response = client.get("/api/agent/models/test-model")
    assert response.status_code == 200
    assert response.json()["name"] == "test-model"

    # Select
    response = client.post("/api/agent/models/test-model/select")
    assert response.status_code == 200
    assert response.json()["is_active"] is True

    # Save
    response = client.post("/api/agent/models/save")
    assert response.status_code == 200
    assert response.json()["status"] == "saved"

    # Delete
    response = client.delete("/api/agent/models/test-model")
    assert response.status_code == 200
    assert response.json()["status"] == "deleted"

    # Verify deleted
    response = client.get("/api/agent/models/test-model")
    assert response.status_code == 404


def test_agent_models_invalid_name(client):
    response = client.post("/api/agent/models", json={
        "name": "bad name!",
        "agent_type": "expectimax",
        "max_depth": 3,
    })
    assert response.status_code == 400


def test_agent_models_invalid_agent_type(client):
    response = client.post("/api/agent/models", json={
        "name": "test-dqn",
        "agent_type": "dqn",
        "max_depth": 3,
    })
    assert response.status_code == 422


def test_agent_play(client):
    response = client.post("/api/agent/play")
    assert response.status_code == 200
    data = response.json()
    assert "history" in data
    assert "final_score" in data
    assert "total_moves" in data


def test_agent_step(client):
    # Create a game first
    game_resp = client.post("/api/game/new")
    game_id = game_resp.json()["game_id"]

    response = client.post("/api/agent/step", json={"game_id": game_id, "online_learn": False})
    assert response.status_code == 200
    data = response.json()
    assert "action" in data
    assert "action_name" in data


def test_agent_step_invalid_game(client):
    fake_id = str(uuid.uuid4())
    response = client.post("/api/agent/step", json={"game_id": fake_id, "online_learn": False})
    assert response.status_code == 404


def test_agent_step_invalid_uuid(client):
    response = client.post("/api/agent/step", json={"game_id": "not-a-uuid", "online_learn": False})
    assert response.status_code == 422
