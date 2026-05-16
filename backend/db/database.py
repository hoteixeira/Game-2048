"""Database connection and session management."""

import os
from pathlib import Path
from sqlalchemy import create_engine
from sqlalchemy.orm import sessionmaker, declarative_base

_default_db_path = Path(__file__).resolve().parent.parent / "data" / "local.db"
_default_url = f"sqlite:///{_default_db_path}"

_raw_db_url = os.getenv("DATABASE_URL", _default_url)
DATABASE_URL = _raw_db_url if _raw_db_url.strip() else _default_url

# Ensure data directory exists for SQLite
if DATABASE_URL.startswith("sqlite:///"):
    db_path = DATABASE_URL.replace("sqlite:///", "")
    # For in-memory SQLite, skip directory creation
    if ":memory:" not in db_path:
        Path(db_path).parent.mkdir(parents=True, exist_ok=True)

_engine_kwargs = {}
if DATABASE_URL.startswith("mysql"):
    _engine_kwargs["pool_pre_ping"] = True
    _engine_kwargs["pool_recycle"] = 3600

engine = create_engine(DATABASE_URL, **_engine_kwargs)
SessionLocal = sessionmaker(autocommit=False, autoflush=False, bind=engine)
Base = declarative_base()


def get_db():
    db = SessionLocal()
    try:
        yield db
    finally:
        db.close()


def init_db():
    Base.metadata.create_all(bind=engine)
