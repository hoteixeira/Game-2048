"""Database-backed routes for leaderboard and history."""

from fastapi import APIRouter, Depends, HTTPException
from pydantic import BaseModel
from sqlalchemy.orm import Session
from sqlalchemy import desc
from .database import get_db
from .models import GameRecord, Leaderboard, TrainingSession

router = APIRouter(prefix="/api/db", tags=["database"])


class GameRecordCreate(BaseModel):
    player_type: str = "human"
    score: int
    max_tile: int
    total_moves: int
    training_session_id: int | None = None


class LeaderboardEntryCreate(BaseModel):
    player_name: str = "Anonymous"
    player_type: str = "human"
    score: int
    max_tile: int


@router.post("/game-record")
def save_game_record(body: GameRecordCreate, db: Session = Depends(get_db)):
    try:
        record = GameRecord(
            player_type=body.player_type,
            score=body.score,
            max_tile=body.max_tile,
            total_moves=body.total_moves,
            training_session_id=body.training_session_id,
        )
        db.add(record)
        db.commit()
        db.refresh(record)
        return {"id": record.id, "status": "saved"}
    except Exception as e:
        db.rollback()
        raise HTTPException(status_code=500, detail=f"Database error: {e}")


@router.get("/game-records")
def get_game_records(limit: int = 20, player_type: str = None, db: Session = Depends(get_db)):
    try:
        query = db.query(GameRecord).order_by(desc(GameRecord.played_at))
        if player_type:
            query = query.filter(GameRecord.player_type == player_type)
        records = query.limit(limit).all()
        return [
            {
                "id": r.id,
                "played_at": r.played_at.isoformat() if r.played_at else None,
                "player_type": r.player_type,
                "score": r.score,
                "max_tile": r.max_tile,
                "total_moves": r.total_moves,
            }
            for r in records
        ]
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Database error: {e}")


@router.post("/leaderboard")
def add_leaderboard_entry(body: LeaderboardEntryCreate, db: Session = Depends(get_db)):
    try:
        entry = Leaderboard(
            player_name=body.player_name,
            player_type=body.player_type,
            score=body.score,
            max_tile=body.max_tile,
        )
        db.add(entry)
        db.commit()
        db.refresh(entry)
        return {"id": entry.id, "status": "saved"}
    except Exception as e:
        db.rollback()
        raise HTTPException(status_code=500, detail=f"Database error: {e}")


@router.get("/leaderboard")
def get_leaderboard(limit: int = 10, db: Session = Depends(get_db)):
    try:
        entries = (
            db.query(Leaderboard)
            .order_by(desc(Leaderboard.score))
            .limit(limit)
            .all()
        )
        return [
            {
                "id": e.id,
                "player_name": e.player_name,
                "player_type": e.player_type,
                "score": e.score,
                "max_tile": e.max_tile,
                "achieved_at": e.achieved_at.isoformat() if e.achieved_at else None,
            }
            for e in entries
        ]
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Database error: {e}")


@router.get("/training-sessions")
def get_training_sessions(limit: int = 10, db: Session = Depends(get_db)):
    try:
        sessions = (
            db.query(TrainingSession)
            .order_by(desc(TrainingSession.started_at))
            .limit(limit)
            .all()
        )
        return [
            {
                "id": s.id,
                "started_at": s.started_at.isoformat() if s.started_at else None,
                "finished_at": s.finished_at.isoformat() if s.finished_at else None,
                "total_episodes": s.total_episodes,
                "completed_episodes": s.completed_episodes,
                "best_score": s.best_score,
                "best_max_tile": s.best_max_tile,
                "avg_score": s.avg_score,
                "status": s.status,
            }
            for s in sessions
        ]
    except Exception as e:
        raise HTTPException(status_code=500, detail=f"Database error: {e}")
