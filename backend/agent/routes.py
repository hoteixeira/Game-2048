"""Agent API routes."""

import uuid
from fastapi import APIRouter, Request, HTTPException
from pydantic import BaseModel, field_validator

router = APIRouter(prefix="/api/agent", tags=["agent"])


class TrainRequest(BaseModel):
    num_episodes: int = 100


class StepRequest(BaseModel):
    game_id: str
    online_learn: bool = False


class ModelCreateRequest(BaseModel):
    name: str
    description: str = ""
    agent_type: str = "expectimax"
    max_depth: int = 4  # for expectimax

    @field_validator("agent_type")
    @classmethod
    def _validate_agent_type(cls, v: str) -> str:
        if v != "expectimax":
            raise ValueError("Only 'expectimax' agent type is supported")
        return v


class ModelSelectRequest(BaseModel):
    name: str


# ─── Training ───

@router.post("/train")
async def start_training(request: Request, body: TrainRequest):
    return {"message": "Expectimax does not require training"}


@router.post("/stop")
async def stop_training(request: Request):
    mgr = request.app.state.model_manager
    mgr.trainer.stop_training()
    mgr.save_active_model()
    return {"status": "stopped"}


@router.get("/status")
async def get_status(request: Request):
    mgr = request.app.state.model_manager
    status = mgr.trainer.get_status()
    status["active_model"] = mgr.active_model_name
    meta = mgr.get_model(mgr.active_model_name) if mgr.active_model_name else None
    status["agent_type"] = meta.get("agent_type", "expectimax") if meta else "expectimax"
    return status


# ─── AI Play ───

@router.post("/play")
async def ai_play(request: Request):
    mgr = request.app.state.model_manager
    history = mgr.trainer.ai_play_game()
    final_score = history[-1]["score"] if history else 0
    max_tile = max((h.get("max_tile", 0) for h in history), default=0)
    mgr.update_meta_after_play(final_score, max_tile)
    return {
        "history": history,
        "final_score": final_score,
        "total_moves": len(history) - 1,
    }


@router.post("/step")
async def ai_step(request: Request, body: StepRequest):
    try:
        uuid.UUID(body.game_id)
    except ValueError:
        raise HTTPException(status_code=422, detail="Invalid game_id UUID")

    mgr = request.app.state.model_manager
    games = request.app.state.games
    game = games.get(body.game_id)
    if not game:
        raise HTTPException(status_code=404, detail="Game not found")

    result = mgr.trainer.ai_step(game, online_learn=body.online_learn)
    if result is None:
        raise HTTPException(status_code=400, detail="No valid moves")

    result["game_id"] = body.game_id
    result["active_model"] = mgr.active_model_name
    return result


@router.get("/metrics")
async def get_metrics(request: Request):
    mgr = request.app.state.model_manager
    return {"metrics": mgr.trainer.metrics_history}


@router.post("/hint")
async def get_hint(request: Request, body: StepRequest):
    try:
        uuid.UUID(body.game_id)
    except ValueError:
        raise HTTPException(status_code=422, detail="Invalid game_id UUID")

    mgr = request.app.state.model_manager
    games = request.app.state.games
    game = games.get(body.game_id)
    if not game:
        raise HTTPException(status_code=404, detail="Game not found")

    hints = mgr.trainer.get_hints(game)
    return hints


# ─── Model Management ───

@router.post("/models")
async def create_model(request: Request, body: ModelCreateRequest):
    mgr = request.app.state.model_manager
    try:
        result = mgr.create_model(body.name, body.description,
                                  agent_type=body.agent_type,
                                  max_depth=body.max_depth)
    except ValueError as e:
        raise HTTPException(status_code=400, detail=str(e))
    return result


@router.get("/models")
async def list_models(request: Request):
    mgr = request.app.state.model_manager
    return {"models": mgr.list_models()}


@router.get("/models/{name}")
async def get_model(request: Request, name: str):
    mgr = request.app.state.model_manager
    meta = mgr.get_model(name)
    if not meta:
        raise HTTPException(status_code=404, detail="Model not found")
    return meta


@router.post("/models/{name}/select")
async def select_model(request: Request, name: str):
    mgr = request.app.state.model_manager
    # Save current model before switching
    mgr.save_active_model()
    meta = mgr.select_model(name)
    if not meta:
        raise HTTPException(status_code=404, detail="Model not found")
    return meta


@router.delete("/models/{name}")
async def delete_model(request: Request, name: str):
    mgr = request.app.state.model_manager
    if mgr.delete_model(name):
        return {"status": "deleted"}
    raise HTTPException(status_code=404, detail="Model not found")


@router.post("/models/save")
async def save_active(request: Request):
    mgr = request.app.state.model_manager
    if mgr.save_active_model():
        return {"status": "saved"}
    raise HTTPException(status_code=400, detail="No active model")
