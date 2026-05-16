# 2048 Expectimax Agent

A production-ready, web-based implementation of the classic 2048 game powered by the **Expectimax search algorithm**. This project demonstrates how classical AI search, when combined with modern bitboard optimizations, can outperform deep reinforcement learning approaches for deterministic games with stochastic elements — all while remaining fully interpretable and requiring zero training.

## Why Expectimax instead of DQN?

After extensive experimentation with both approaches, we migrated the entire stack to **Expectimax-only**. Here is why Expectimax is objectively superior for 2048:

| Dimension | Expectimax | DQN (Deep Q-Network) |
|-----------|------------|----------------------|
| **Training** | None required. Works out-of-the-box. | Hours/days of GPU training; unstable convergence. |
| **Stochasticity** | Explicitly models chance nodes (tile spawn probabilities). | Treats random spawns as environment noise; struggles to credit/blame correctly. |
| **Interpretability** | Decisions are traceable: "Move left scores 12,345 because it keeps the board monotonic." | Black-box neural network; impossible to debug individual decisions. |
| **Consistency** | Deterministic heuristic; same board always yields same optimal move. | Policy drift, catastrophic forgetting, and moving-target instability. |
| **Performance** | ~5 ms/move (Rust), ~200 ms/move (Python) at depth 3. | Inference is fast, but training is computationally expensive and fragile. |
| **Dependencies** | Zero ML frameworks. Lean Docker images. | Requires PyTorch/TensorFlow, CUDA drivers, large memory footprint. |
| **State-space fit** | 2048's branching factor is manageable with bitboard lookup tables (65,536 entries). | CNNs generalize poorly to sparse, high-dimensional discrete state spaces like 2048. |

**The bottom line:** 2048 is a game of perfect information with a small, discrete action space and a stochastic spawn mechanism. Expectimax exploits this structure exactly — it plans through the randomness rather than learning to ignore it. DQN, by contrast, must approximate value functions over an enormous state space (≈ 2^64 board configurations) and frequently gets trapped in local optima or plateaus. For this domain, classical search beats deep learning.

## Architecture Overview

```text
┌─────────────────────────────────────────────────────────────┐
│                     Vue.js 3 Frontend                        │
│  (Tailwind CSS, Heroicons, Vitest test suite)               │
└─────────────────────────┬───────────────────────────────────┘
                          │ HTTP / WebSocket
          ┌───────────────┴───────────────┐
          ▼                               ▼
┌─────────────────────┐         ┌─────────────────────┐
│  Python Backend v1  │         │   Rust Backend v2   │
│  FastAPI + Uvicorn  │         │   Axum + Tokio      │
│  Expectimax (Py)    │         │   Expectimax (Rust) │
│  SQLite / MySQL     │         │   SQLite / MySQL    │
└─────────────────────┘         └─────────────────────┘
```

Both backends expose the **same REST API** and **WebSocket contract**, so the frontend can switch between them transparently.

## Tech Stack

| Layer | Technology |
|-------|------------|
| Frontend | Vue.js 3, Tailwind CSS 4, Vite, Vitest, jsdom |
| Backend v1 | FastAPI, Python 3.12, Uvicorn, SQLAlchemy |
| Backend v2 | Axum, Rust 1.86, Tokio, sqlx |
| AI Engine | Expectimax with 64-bit bitboard + precomputed lookup tables |
| Database | SQLite (default) or MySQL 8 |
| Realtime | WebSocket (native FastAPI / axum) |
| Infra | Docker, Docker Compose, Nginx |

## Project Structure

```text
2048-reinforced-learning/
├── .env                          # Environment variables template
├── docker-compose.yml            # Orchestrates frontend + both backends
├── .gitlab-ci.yml                # CI pipeline (build → test → deploy)
│
├── backend/                      # Python backend v1 — port 3300
│   ├── Dockerfile
│   ├── requirements.txt
│   ├── pytest.ini
│   ├── main.py                   # FastAPI app, CORS, lifespan, WS
│   ├── game/
│   │   ├── logic.py              # 2048 engine (move, merge, spawn)
│   │   └── routes.py             # /api/game/* endpoints
│   ├── agent/
│   │   ├── expectimax.py         # Bitboard Expectimax search
│   │   ├── model_manager.py      # Expectimax model manager
│   │   └── routes.py             # /api/agent/* endpoints
│   ├── db/
│   │   ├── database.py           # SQLAlchemy engine (SQLite fallback)
│   │   ├── models.py             # ORM models
│   │   └── routes.py             # /api/db/* endpoints
│   ├── ws/
│   │   └── manager.py            # WebSocket broadcast manager
│   └── tests/                    # 41 pytest tests
│       ├── test_game_logic.py
│       ├── test_expectimax.py
│       ├── test_api_game.py
│       ├── test_api_agent.py
│       ├── test_api_db.py
│       └── test_ws.py
│
├── backend-rust/                 # Rust backend v2 — port 3302
│   ├── Dockerfile
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs               # Axum server, CORS, graceful shutdown
│       ├── lib.rs                # Library root for tests
│       ├── game.rs               # 2048 engine + unit tests
│       ├── expectimax.rs         # Expectimax + unit tests
│       ├── state.rs              # Shared AppState
│       ├── ws.rs                 # WebSocket manager
│       ├── db.rs                 # sqlx MySQL/SQLite pool
│       └── routes/
│           ├── mod.rs
│           ├── game.rs
│           ├── agent.rs
│           └── db.rs
│   └── tests/
│       └── integration_tests.rs  # 9 Axum integration tests
│
└── frontend/                     # Vue.js frontend — port 3301
    ├── Dockerfile
    ├── nginx.conf
    ├── package.json
    ├── vite.config.js
    ├── index.html
    └── src/
        ├── main.js
        ├── App.vue
        ├── assets/main.css
        ├── composables/
        │   ├── useGame.js
        │   ├── useBackend.js
        │   ├── useAgent.js
        │   ├── useModels.js
        │   └── useDebug.js
        ├── components/
        │   ├── BackendSelector.vue
        │   ├── GameBoard.vue
        │   ├── GameTile.vue
        │   ├── ControlPanel.vue
        │   ├── ModelSelector.vue
        │   ├── TrainingStats.vue
        │   └── DebugBox.vue
        └── __tests__/            # 14 Vitest tests
            ├── useGame.test.js
            ├── useBackend.test.js
            ├── useModels.test.js
            ├── GameBoard.test.js
            └── ControlPanel.test.js
```

## Getting Started

### Docker Compose (recommended)

```bash
docker compose up --build
```

| Service | URL | Description |
|---------|-----|-------------|
| Frontend | http://localhost:3301 | Vue.js app + Nginx |
| Backend Python | http://localhost:3300 | FastAPI (Expectimax) |
| Backend Rust | http://localhost:3302 | Axum (Expectimax nativo) |

### Local Development

**Backend Python (v1):**

```bash
cd backend
python3 -m venv .venv
source .venv/bin/activate
pip install -r requirements.txt

# Optional: set database (defaults to SQLite in ./data/local.db)
export DATABASE_URL="sqlite:///./data/local.db"

python -m uvicorn main:app --host 0.0.0.0 --port 8000 --reload
```

Run tests:
```bash
cd backend
pytest tests -v
```

**Backend Rust (v2):**

```bash
cd backend-rust

# Optional: define database URL and search depth
export DATABASE_URL="sqlite:./data/local.db"
export EXPECTIMAX_DEPTH=3

cargo run --release
# Server starts at http://localhost:8000
```

Run tests:
```bash
cd backend-rust
cargo test --release
```

**Frontend:**

```bash
cd frontend
npm install
npm run dev
```

Open http://localhost:5173. The Vite dev server proxies:
- `/api` and `/ws` → Python backend on `localhost:8000`
- `/v2/api` and `/v2/ws` → Rust backend on `localhost:8001`

Run tests:
```bash
cd frontend
npm test
```

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/api/game/new` | Create a new game |
| POST | `/api/game/move` | Execute a move (direction 0-3) |
| GET | `/api/game/state/{id}` | Get current game state |
| POST | `/api/agent/train` | Stub — Expectimax does not train |
| POST | `/api/agent/stop` | Stub — no-op |
| GET | `/api/agent/status` | Agent status & metrics |
| POST | `/api/agent/step` | AI plays one move |
| POST | `/api/agent/play` | AI plays a full game |
| GET | `/api/agent/metrics` | Cumulative metrics |
| POST | `/api/agent/models` | Create/update Expectimax model (depth) |
| GET | `/api/agent/models` | List models |
| POST | `/api/agent/models/{name}/select` | Select active model |
| DELETE | `/api/agent/models/{name}` | Delete a model |
| GET | `/api/db/leaderboard` | Get leaderboard |
| GET | `/api/db/game-records` | Get game history |
| GET | `/api/health` | Health check |
| WS | `/ws/training` | Live agent updates |

The Rust backend exposes the identical surface. Prefix with `/v2` when routing through Nginx (production) or use the Vite proxy (development).

## Expectimax Implementation

### Bitboard Representation

The 4×4 board is packed into a 64-bit integer. Each cell occupies 4 bits (a nybble) storing `log2(tile_value)`, where `0` means empty.

```text
Row 0 → bits 0..15   |  Row 1 → bits 16..31
Row 2 → bits 32..47  |  Row 3 → bits 48..63
```

### Precomputed Lookup Tables (65,536 entries each)

| Table | Purpose |
|-------|---------|
| `MOVE_LEFT` | Result of sliding a row left |
| `MOVE_RIGHT` | Result of sliding a row right |
| `HEUR_SCORE` | Heuristic value of a row (empty + merge + monotonicity + smoothness) |
| `MERGE_SCORE` | Points earned from merges in a row |

### Search Tree

```text
Max node    → tries all 4 moves, picks best expected heuristic score
Chance node → averages over all empty cells × tile probabilities
              (90% spawn tile-2, 10% spawn tile-4)
```

Default depth is **3**:
- **Rust**: ~5 ms/move (release build)
- **Python**: ~200 ms/move (CPython with numpy)

### Heuristic Weights

| Component | Weight | Rationale |
|-----------|--------|-----------|
| Empty cells | 270 | More empty space = more future options |
| Merge potential | 700 | Reward adjacent equal tiles |
| Monotonicity | 47 | Penalize non-monotonic rows/cols |
| Smoothness | 10 | Penalize large jumps between neighbors |

These weights were hand-tuned and provide a strong baseline capable of consistently reaching the 2048 tile and often 4096.

## Security & Production Readiness

- **CORS**: Origins are configurable via `ALLOWED_ORIGINS` env var. Wildcard `*` is never used with credentials in production.
- **Headers**: `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, `Referrer-Policy: no-referrer` are set by default.
- **Input Validation**: All game IDs are validated as UUIDs. Request bodies use Pydantic/serde models, not raw dicts.
- **Path Sanitization**: Model names are restricted to `[a-zA-Z0-9_-]+` to prevent directory traversal.
- **Database**: Falls back to SQLite when `DATABASE_URL` is unset — no hardcoded credentials.
- **Graceful Shutdown**: Rust backend handles `SIGINT` cleanly; Python backend saves active model on shutdown.
- **Dependency Scanning**: Vite and transitive dependencies were updated to resolve known CVEs.

## Test Coverage

| Suite | Framework | Tests | Status |
|-------|-----------|-------|--------|
| Python backend | pytest | 41 | ✅ Pass |
| Rust backend | cargo test | 28 (19 unit + 9 integration) | ✅ Pass |
| Frontend | Vitest | 14 | ✅ Pass |

Run all suites locally:

```bash
# Python
cd backend && pytest tests -v

# Rust
cd backend-rust && cargo test --release

# Frontend
cd frontend && npm test
```

## CI / CD

The `.gitlab-ci.yml` pipeline runs in three stages:

1. **Build** — installs dependencies for Python, Rust, and Node.
2. **Test** — executes `pytest`, `cargo test`, and `npm test`.
3. **Deploy** — builds Docker images and deploys on `main` branch merges.

## Future Improvements

- [ ] Mobile-responsive layout with touch/swipe controls
- [ ] Replay viewer to step through recorded games frame by frame
- [ ] N-tuple networks as an alternative heuristic learner
- [ ] Monte Carlo Tree Search (MCTS) hybrid for deeper lookahead
- [ ] Export metrics to Prometheus/Grafana
- [ ] User authentication for the leaderboard
- [ ] Multi-threaded Expectimax in Python (Rust already benefits from native parallelism)

## License

MIT — feel free to use, modify, and distribute.
