"""Manages multiple named expectimax models with metadata."""

import os
import json
import re
import shutil
from datetime import datetime, timezone
from pathlib import Path

from agent.expectimax import ExpectimaxAgent

_default_models_dir = Path(__file__).resolve().parent.parent / "data" / "models"
MODELS_DIR = Path(os.getenv("MODELS_DIR", str(_default_models_dir)))

AGENT_TYPES = {"expectimax"}

_NAME_PATTERN = re.compile(r"^[a-zA-Z0-9_-]+$")


def _validate_name(name: str) -> None:
    if not _NAME_PATTERN.match(name):
        raise ValueError(
            f"Invalid model name '{name}'. Only alphanumeric, underscore, and hyphen allowed."
        )


def _create_agent(**kwargs):
    """Factory to create an ExpectimaxAgent."""
    return ExpectimaxAgent(max_depth=kwargs.get("max_depth", 3))


class ModelManager:
    def __init__(self):
        MODELS_DIR.mkdir(parents=True, exist_ok=True)
        self.active_model_name: str | None = None
        self.trainer = ExpectimaxAgent()
        self._auto_select()

    def _auto_select(self):
        """Auto-create a default model if none exist, and select the first available."""
        models = self.list_models()
        if not models:
            self.create_model("default", "Auto-created default model", max_depth=3)
            models = self.list_models()
        if models and not self.active_model_name:
            self.select_model(models[0]["name"])

    def _model_dir(self, name: str) -> Path:
        return MODELS_DIR / name

    def _meta_path(self, name: str) -> Path:
        return self._model_dir(name) / "meta.json"

    def _weights_path(self, name: str) -> Path:
        return self._model_dir(name) / "model.pth"

    def _read_meta(self, name: str) -> dict | None:
        path = self._meta_path(name)
        if path.exists():
            return json.loads(path.read_text())
        return None

    def _write_meta(self, name: str, meta: dict):
        path = self._meta_path(name)
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(meta, indent=2, default=str))

    def create_model(self, name: str, description: str = "",
                     agent_type: str = "expectimax", **kwargs) -> dict:
        _validate_name(name)
        if agent_type != "expectimax":
            raise ValueError(f"Only expectimax agent type is supported, got '{agent_type}'")

        model_dir = self._model_dir(name)
        if model_dir.exists():
            raise ValueError(f"Model '{name}' already exists")

        model_dir.mkdir(parents=True, exist_ok=True)

        meta = {
            "name": name,
            "description": description,
            "agent_type": "expectimax",
            "created_at": datetime.now(timezone.utc).isoformat(),
            "updated_at": datetime.now(timezone.utc).isoformat(),
            "total_episodes": 0,
            "total_train_steps": 0,
            "total_games_played": 0,
            "best_score": 0,
            "best_max_tile": 0,
            "avg_score_last_100": 0.0,
            "training_history": [],
            "hyperparameters": {
                "max_depth": kwargs.get("max_depth", 3),
            },
        }

        self._write_meta(name, meta)

        # Save initial config
        agent = _create_agent(**kwargs)
        agent.save_model(str(self._weights_path(name)))

        return meta

    def list_models(self) -> list[dict]:
        models = []
        if not MODELS_DIR.exists():
            return models
        for d in sorted(MODELS_DIR.iterdir()):
            if d.is_dir():
                meta = self._read_meta(d.name)
                if meta:
                    meta["is_active"] = (d.name == self.active_model_name)
                    models.append(meta)
        return models

    def get_model(self, name: str) -> dict | None:
        meta = self._read_meta(name)
        if meta:
            meta["is_active"] = (name == self.active_model_name)
        return meta

    def delete_model(self, name: str) -> bool:
        model_dir = self._model_dir(name)
        if not model_dir.exists():
            return False
        if name == self.active_model_name:
            self.active_model_name = None
        shutil.rmtree(model_dir)
        return True

    def select_model(self, name: str) -> dict | None:
        meta = self._read_meta(name)
        if not meta:
            return None

        hp = meta.get("hyperparameters", {})
        max_depth = hp.get("max_depth", 3)

        # Recreate agent with saved depth
        self.trainer = ExpectimaxAgent(max_depth=max_depth)

        weights_path = self._weights_path(name)
        if weights_path.exists():
            try:
                self.trainer.load_model(str(weights_path))
            except Exception as e:
                import logging
                logging.getLogger(__name__).warning(
                    f"Could not load config for '{name}', using fresh agent: {e}"
                )
                self.trainer = ExpectimaxAgent(max_depth=max_depth)
                self.trainer.save_model(str(weights_path))

        self.active_model_name = name
        meta["is_active"] = True
        return meta

    def save_active_model(self) -> bool:
        if not self.active_model_name:
            return False

        name = self.active_model_name
        self.trainer.save_model(str(self._weights_path(name)))

        meta = self._read_meta(name)
        if meta:
            meta["updated_at"] = datetime.now(timezone.utc).isoformat()
            self._write_meta(name, meta)
        return True

    def update_meta_after_training(self, session_info: dict):
        if not self.active_model_name:
            return
        meta = self._read_meta(self.active_model_name)
        if not meta:
            return

        meta["training_history"].append({
            "timestamp": datetime.now(timezone.utc).isoformat(),
            "episodes": session_info.get("episodes", 0),
            "avg_score": session_info.get("avg_score", 0),
            "avg_loss": session_info.get("avg_loss", 0),
            "best_score": session_info.get("best_score", 0),
            "best_max_tile": session_info.get("best_max_tile", 0),
        })
        # Keep last 50 training sessions
        meta["training_history"] = meta["training_history"][-50:]
        self._write_meta(self.active_model_name, meta)
        self.save_active_model()

    def update_meta_after_play(self, score: int, max_tile: int):
        if not self.active_model_name:
            return
        meta = self._read_meta(self.active_model_name)
        if not meta:
            return

        meta["total_games_played"] = meta.get("total_games_played", 0) + 1
        meta["best_score"] = max(meta.get("best_score", 0), score)
        meta["best_max_tile"] = max(meta.get("best_max_tile", 0), max_tile)
        meta["updated_at"] = datetime.now(timezone.utc).isoformat()
        self._write_meta(self.active_model_name, meta)
