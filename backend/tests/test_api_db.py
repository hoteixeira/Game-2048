

def test_game_record_create_and_list(client):
    response = client.post("/api/db/game-record", json={
        "player_type": "ai",
        "score": 1234,
        "max_tile": 128,
        "total_moves": 50,
        "training_session_id": None,
    })
    assert response.status_code == 200
    data = response.json()
    assert data["status"] == "saved"
    record_id = data["id"]

    response = client.get("/api/db/game-records?limit=10")
    assert response.status_code == 200
    records = response.json()
    assert any(r["id"] == record_id for r in records)


def test_leaderboard_create_and_list(client):
    response = client.post("/api/db/leaderboard", json={
        "player_name": "TestPlayer",
        "player_type": "human",
        "score": 5678,
        "max_tile": 256,
    })
    assert response.status_code == 200
    data = response.json()
    assert data["status"] == "saved"
    entry_id = data["id"]

    response = client.get("/api/db/leaderboard?limit=10")
    assert response.status_code == 200
    entries = response.json()
    assert any(e["id"] == entry_id for e in entries)
