

def test_websocket_ping_pong(client):
    with client.websocket_connect("/ws/training") as websocket:
        websocket.send_text("ping")
        data = websocket.receive_text()
        assert data == "pong"
