"""WebSocket connection manager for broadcasting training updates."""

import asyncio
import logging
from fastapi import WebSocket

logger = logging.getLogger(__name__)


class ConnectionManager:
    def __init__(self):
        self.active_connections: list[WebSocket] = []

    async def connect(self, websocket: WebSocket):
        await websocket.accept()
        self.active_connections.append(websocket)
        logger.info(f"WebSocket connected, total: {len(self.active_connections)}")

    def disconnect(self, websocket: WebSocket):
        if websocket in self.active_connections:
            self.active_connections.remove(websocket)
        logger.info(f"WebSocket disconnected, total: {len(self.active_connections)}")

    async def broadcast(self, data: dict):
        dead = []
        for conn in self.active_connections:
            try:
                await conn.send_json(data)
            except Exception:
                dead.append(conn)
        for conn in dead:
            self.disconnect(conn)

    def broadcast_sync(self, data: dict, loop: asyncio.AbstractEventLoop):
        """Call from a non-async thread to broadcast."""
        try:
            future = asyncio.run_coroutine_threadsafe(self.broadcast(data), loop)
            future.result(timeout=5)
        except Exception as e:
            logger.warning(f"Broadcast failed: {e}")
