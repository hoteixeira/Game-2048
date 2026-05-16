import os
import tempfile
import pytest
from fastapi.testclient import TestClient

os.environ["DATABASE_URL"] = f"sqlite:///{tempfile.mktemp(suffix='.db')}"
os.environ["MODELS_DIR"] = tempfile.mkdtemp(prefix="2048_test_models_")

from main import app


@pytest.fixture
def client():
    with TestClient(app) as c:
        yield c
