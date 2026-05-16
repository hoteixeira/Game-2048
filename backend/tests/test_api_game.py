import uuid


def test_new_game(client):
    response = client.post("/api/game/new")
    assert response.status_code == 200
    data = response.json()
    assert "game_id" in data
    assert "board" in data
    assert data["score"] == 0
    assert not data["game_over"]
    # Validate UUID
    uuid.UUID(data["game_id"])


def test_move(client):
    new_resp = client.post("/api/game/new")
    game_id = new_resp.json()["game_id"]

    response = client.post("/api/game/move", json={"game_id": game_id, "direction": 3})
    assert response.status_code == 200
    data = response.json()
    assert data["game_id"] == game_id
    assert "valid_move" in data
    assert "score_gained" in data


def test_get_state(client):
    new_resp = client.post("/api/game/new")
    game_id = new_resp.json()["game_id"]

    response = client.get(f"/api/game/state/{game_id}")
    assert response.status_code == 200
    data = response.json()
    assert data["game_id"] == game_id
    assert "board" in data


def test_invalid_game_id_404(client):
    fake_id = str(uuid.uuid4())
    response = client.get(f"/api/game/state/{fake_id}")
    assert response.status_code == 404
    assert response.json()["detail"] == "Game not found"


def test_invalid_uuid_422(client):
    response = client.get("/api/game/state/not-a-uuid")
    assert response.status_code == 422


def test_move_invalid_game(client):
    fake_id = str(uuid.uuid4())
    response = client.post("/api/game/move", json={"game_id": fake_id, "direction": 3})
    assert response.status_code == 404


def test_move_invalid_uuid(client):
    response = client.post("/api/game/move", json={"game_id": "not-a-uuid", "direction": 3})
    assert response.status_code == 422
