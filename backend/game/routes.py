"""Game API routes."""

import uuid
from fastapi import APIRouter, Request, HTTPException
from pydantic import BaseModel
from .logic import Game2048

router = APIRouter(prefix="/api/game", tags=["game"])


def _get_games(request: Request) -> dict:
    return request.app.state.games


class MoveRequest(BaseModel):
    game_id: str
    direction: int


@router.post("/new")
def new_game(request: Request):
    games = _get_games(request)
    game_id = str(uuid.uuid4())
    game = Game2048()
    games[game_id] = game
    state = game.get_state()
    state["game_id"] = game_id
    return state


@router.post("/move")
def make_move(request: Request, body: MoveRequest):
    games = _get_games(request)
    try:
        uuid.UUID(body.game_id)
    except ValueError:
        raise HTTPException(status_code=422, detail="Invalid game_id UUID")

    game = games.get(body.game_id)
    if not game:
        raise HTTPException(status_code=404, detail="Game not found")
    valid, score_gained = game.move(body.direction)
    state = game.get_state()
    state["game_id"] = body.game_id
    state["valid_move"] = valid
    state["score_gained"] = score_gained
    return state


@router.get("/state/{game_id}")
def get_state(request: Request, game_id: str):
    games = _get_games(request)
    try:
        uuid.UUID(game_id)
    except ValueError:
        raise HTTPException(status_code=422, detail="Invalid game_id UUID")

    game = games.get(game_id)
    if not game:
        raise HTTPException(status_code=404, detail="Game not found")
    state = game.get_state()
    state["game_id"] = game_id
    return state
