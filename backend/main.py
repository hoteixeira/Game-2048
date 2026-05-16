"""FastAPI application entry point."""

import logging
import os
from contextlib import asynccontextmanager
from fastapi import FastAPI, WebSocket, WebSocketDisconnect, Request
from fastapi.middleware.cors import CORSMiddleware

from game.routes import router as game_router
from agent.routes import router as agent_router
from db.routes import router as db_router
from db.database import init_db
from agent.model_manager import ModelManager
from ws.manager import ConnectionManager

logger = logging.getLogger(__name__)


@asynccontextmanager
async def lifespan(app: FastAPI):
    # Startup
    app.state.games = {}
    app.state.ws_manager = ConnectionManager()
    app.state.model_manager = ModelManager()
    try:
        init_db()
        logger.info("Database initialized successfully")
    except Exception as e:
        logger.warning(f"Database not available, running without persistence: {e}")
    yield
    # Shutdown
    mgr = app.state.model_manager
    mgr.save_active_model()


app = FastAPI(title="2048 RL", version="1.0.0", lifespan=lifespan)

# CORS
_allowed_origins_env = os.getenv("ALLOWED_ORIGINS")
if _allowed_origins_env:
    allow_origins = [o.strip() for o in _allowed_origins_env.split(",") if o.strip()]
    allow_credentials = True
else:
    allow_origins = []
    allow_credentials = False

app.add_middleware(
    CORSMiddleware,
    allow_origins=allow_origins,
    allow_credentials=allow_credentials,
    allow_methods=["*"],
    allow_headers=["*"],
)


# Security headers middleware
@app.middleware("http")
async def security_headers(request: Request, call_next):
    response = await call_next(request)
    response.headers["X-Content-Type-Options"] = "nosniff"
    response.headers["X-Frame-Options"] = "DENY"
    response.headers["Referrer-Policy"] = "no-referrer"
    return response


app.include_router(game_router)
app.include_router(agent_router)
app.include_router(db_router)


@app.get("/api/health")
def health():
    return {"status": "ok"}


@app.websocket("/ws/training")
async def training_ws(websocket: WebSocket):
    manager = app.state.ws_manager
    await manager.connect(websocket)
    try:
        while True:
            data = await websocket.receive_text()
            if data == "ping":
                await websocket.send_text("pong")
    except WebSocketDisconnect:
        manager.disconnect(websocket)
    except Exception:
        manager.disconnect(websocket)


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8000, reload=True)
