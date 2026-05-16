"""SQLAlchemy ORM models."""

from datetime import datetime, timezone
from sqlalchemy import Column, Integer, Float, String, DateTime, Text, JSON
from .database import Base


class TrainingSession(Base):
    __tablename__ = "training_sessions"

    id = Column(Integer, primary_key=True, autoincrement=True)
    started_at = Column(DateTime, default=lambda: datetime.now(timezone.utc))
    finished_at = Column(DateTime, nullable=True)
    total_episodes = Column(Integer, nullable=False)
    completed_episodes = Column(Integer, default=0)
    final_epsilon = Column(Float, nullable=True)
    best_score = Column(Integer, default=0)
    best_max_tile = Column(Integer, default=0)
    avg_score = Column(Float, default=0.0)
    avg_loss = Column(Float, default=0.0)
    status = Column(String(20), default="running")  # running, completed, stopped
    hyperparameters = Column(JSON, nullable=True)


class GameRecord(Base):
    __tablename__ = "game_records"

    id = Column(Integer, primary_key=True, autoincrement=True)
    played_at = Column(DateTime, default=lambda: datetime.now(timezone.utc))
    player_type = Column(String(10), nullable=False)  # human, ai
    score = Column(Integer, nullable=False)
    max_tile = Column(Integer, nullable=False)
    total_moves = Column(Integer, nullable=False)
    training_session_id = Column(Integer, nullable=True)


class Leaderboard(Base):
    __tablename__ = "leaderboard"

    id = Column(Integer, primary_key=True, autoincrement=True)
    player_name = Column(String(100), default="Anonymous")
    player_type = Column(String(10), nullable=False)  # human, ai
    score = Column(Integer, nullable=False)
    max_tile = Column(Integer, nullable=False)
    achieved_at = Column(DateTime, default=lambda: datetime.now(timezone.utc))
