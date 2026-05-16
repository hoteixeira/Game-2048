"""Expectimax search agent for 2048.

Based on the approach described by nneonneo:
https://stackoverflow.com/questions/22342854/what-is-the-optimal-algorithm-for-the-game-2048

Uses precomputed row lookup tables for fast heuristic evaluation
and expectimax tree search alternating between maximization (moves)
and expectation (random tile spawns weighted by probability).
"""

import math
import numpy as np
from game.logic import Game2048

# ── Precomputed row tables ──
# Row is packed as 4 nybbles in a 16-bit int: cell0 | (cell1<<4) | (cell2<<8) | (cell3<<12)
# Each nybble stores log2(tile_value), 0 = empty.

_MOVE_LEFT = [0] * 65536
_MOVE_RIGHT = [0] * 65536
_HEUR_SCORE = [0.0] * 65536
_MERGE_SCORE = [0.0] * 65536  # actual game score from merges

# Heuristic weights (tuned for good performance)
_EMPTY_W = 270.0
_MERGE_W = 700.0
_MONO_W = 47.0
_SMOOTH_W = 10.0


def _pack_row(c0, c1, c2, c3):
    return c0 | (c1 << 4) | (c2 << 8) | (c3 << 12)


def _unpack_row(row):
    return row & 0xF, (row >> 4) & 0xF, (row >> 8) & 0xF, (row >> 12) & 0xF


def _reverse_row(row):
    c0, c1, c2, c3 = _unpack_row(row)
    return _pack_row(c3, c2, c1, c0)


def _slide_left(c0, c1, c2, c3):
    """Slide and merge a row to the left. Returns (new_row_packed, merge_score)."""
    tiles = [c for c in (c0, c1, c2, c3) if c != 0]
    merged = []
    score = 0
    i = 0
    while i < len(tiles):
        if i + 1 < len(tiles) and tiles[i] == tiles[i + 1]:
            new_val = tiles[i] + 1  # log2 representation, so +1 = double
            merged.append(new_val)
            score += (1 << new_val)  # actual score = 2^new_val
            i += 2
        else:
            merged.append(tiles[i])
            i += 1
    while len(merged) < 4:
        merged.append(0)
    return _pack_row(merged[0], merged[1], merged[2], merged[3]), score


def _compute_heuristic(c0, c1, c2, c3):
    """Compute heuristic score for a single row."""
    cells = [c0, c1, c2, c3]
    score = 0.0

    # Empty tiles bonus
    empty = sum(1 for c in cells if c == 0)
    score += empty * _EMPTY_W

    # Merge potential: adjacent equal non-zero tiles
    for i in range(3):
        if cells[i] != 0 and cells[i] == cells[i + 1]:
            score += _MERGE_W

    # Monotonicity: reward rows that are monotonically increasing or decreasing
    # Compute penalty for non-monotonic sections, weighted by tile rank
    mono_left = 0.0
    mono_right = 0.0
    for i in range(3):
        if cells[i] > cells[i + 1]:
            mono_left += (cells[i] - cells[i + 1]) * (cells[i])
        elif cells[i + 1] > cells[i]:
            mono_right += (cells[i + 1] - cells[i]) * (cells[i + 1])
    score -= _MONO_W * min(mono_left, mono_right)

    # Smoothness: penalty for large differences between adjacent tiles
    for i in range(3):
        if cells[i] != 0 and cells[i + 1] != 0:
            score -= _SMOOTH_W * abs(cells[i] - cells[i + 1])

    return score


def _init_tables():
    """Precompute lookup tables for all 65536 possible rows."""
    for row in range(65536):
        c0, c1, c2, c3 = _unpack_row(row)

        # Move tables
        new_row, merge_score = _slide_left(c0, c1, c2, c3)
        _MOVE_LEFT[row] = new_row
        _MERGE_SCORE[row] = float(merge_score)

        rev = _reverse_row(row)
        new_rev, _ = _slide_left(*_unpack_row(rev))
        _MOVE_RIGHT[row] = _reverse_row(new_rev)

        # Heuristic table
        _HEUR_SCORE[row] = _compute_heuristic(c0, c1, c2, c3)


_init_tables()


# ── Bitboard operations ──
# Board is a 64-bit integer: row0 (bits 0-15) | row1 (bits 16-31) | row2 (bits 32-47) | row3 (bits 48-63)

def board_to_int(board: np.ndarray) -> int:
    """Convert 4x4 numpy board to 64-bit integer representation."""
    val = 0
    for i in range(4):
        for j in range(4):
            tile = board[i, j]
            nybble = int(math.log2(tile)) if tile > 0 else 0
            val |= (nybble << (16 * i + 4 * j))
    return val


def int_to_board(val: int) -> np.ndarray:
    """Convert 64-bit integer to 4x4 numpy board."""
    board = np.zeros((4, 4), dtype=int)
    for i in range(4):
        for j in range(4):
            nybble = (val >> (16 * i + 4 * j)) & 0xF
            board[i, j] = (1 << nybble) if nybble > 0 else 0
    return board


def _get_row(board: int, i: int) -> int:
    return (board >> (16 * i)) & 0xFFFF


def _set_row(board: int, i: int, row: int) -> int:
    mask = 0xFFFF << (16 * i)
    return (board & ~mask) | (row << (16 * i))


def _get_col(board: int, j: int) -> int:
    """Extract column j as a 16-bit row (top=low nybble)."""
    c0 = (board >> (4 * j)) & 0xF
    c1 = (board >> (16 + 4 * j)) & 0xF
    c2 = (board >> (32 + 4 * j)) & 0xF
    c3 = (board >> (48 + 4 * j)) & 0xF
    return _pack_row(c0, c1, c2, c3)


def _set_col(board: int, j: int, col: int) -> int:
    """Set column j from a 16-bit packed row."""
    c0, c1, c2, c3 = _unpack_row(col)
    for i, c in enumerate([c0, c1, c2, c3]):
        shift = 16 * i + 4 * j
        board = (board & ~(0xF << shift)) | (c << shift)
    return board


def move_board(board: int, direction: int) -> tuple[int, int]:
    """Apply a move. Returns (new_board, score_gained). direction: 0=up,1=right,2=down,3=left."""
    new_board = board
    score = 0

    if direction == 3:  # left
        for i in range(4):
            row = _get_row(board, i)
            new_board = _set_row(new_board, i, _MOVE_LEFT[row])
            score += int(_MERGE_SCORE[row])
    elif direction == 1:  # right
        for i in range(4):
            row = _get_row(board, i)
            new_board = _set_row(new_board, i, _MOVE_RIGHT[row])
            rev = _reverse_row(row)
            score += int(_MERGE_SCORE[rev])
    elif direction == 0:  # up
        for j in range(4):
            col = _get_col(board, j)
            new_board = _set_col(new_board, j, _MOVE_LEFT[col])
            score += int(_MERGE_SCORE[col])
    elif direction == 2:  # down
        for j in range(4):
            col = _get_col(board, j)
            new_board = _set_col(new_board, j, _MOVE_RIGHT[col])
            rev = _reverse_row(col)
            score += int(_MERGE_SCORE[rev])

    return new_board, score


def eval_board(board: int) -> float:
    """Evaluate board heuristic using precomputed row/column tables."""
    score = 0.0
    for i in range(4):
        score += _HEUR_SCORE[_get_row(board, i)]
    for j in range(4):
        score += _HEUR_SCORE[_get_col(board, j)]
    return score


def get_empty_cells(board: int) -> list[tuple[int, int]]:
    """Return list of (row, col) positions of empty cells."""
    cells = []
    for i in range(4):
        for j in range(4):
            if (board >> (16 * i + 4 * j)) & 0xF == 0:
                cells.append((i, j))
    return cells


def place_tile(board: int, row: int, col: int, tile_rank: int) -> int:
    """Place a tile (by rank, e.g. 1=2, 2=4) at (row, col)."""
    shift = 16 * row + 4 * col
    return board | (tile_rank << shift)


# ── Expectimax search ──

class ExpectimaxSearch:
    def __init__(self, max_depth: int = 3):
        self.max_depth = max_depth
        self._cache = {}

    def clear_cache(self):
        self._cache.clear()

    def best_move(self, board: int) -> tuple[int, float]:
        """Find the best move using expectimax. Returns (direction, score)."""
        self.clear_cache()
        best_dir = -1
        best_score = -float("inf")

        for d in range(4):
            new_board, _ = move_board(board, d)
            if new_board == board:
                continue
            score = self._expect_node(new_board, self.max_depth - 1)
            if score > best_score:
                best_score = score
                best_dir = d

        return best_dir, best_score

    def evaluate_moves(self, board: int) -> list[dict]:
        """Evaluate all 4 moves and return their heuristic scores.
        Returns list of dicts with direction, score, validity.
        """
        self.clear_cache()
        results = []
        for d in range(4):
            new_board, move_score = move_board(board, d)
            if new_board == board:
                results.append({
                    "direction": d,
                    "direction_name": Game2048.DIRECTIONS[d],
                    "valid": False,
                    "heuristic_score": None,
                    "move_score": 0,
                })
            else:
                score = self._expect_node(new_board, self.max_depth - 1)
                results.append({
                    "direction": d,
                    "direction_name": Game2048.DIRECTIONS[d],
                    "valid": True,
                    "heuristic_score": round(score, 2),
                    "move_score": move_score,
                })
        return results

    def _max_node(self, board: int, depth: int) -> float:
        best = -float("inf")
        for d in range(4):
            new_board, _ = move_board(board, d)
            if new_board == board:
                continue
            score = self._expect_node(new_board, depth - 1)
            if score > best:
                best = score
        return best if best > -float("inf") else eval_board(board)

    def _expect_node(self, board: int, depth: int) -> float:
        if depth <= 0:
            return eval_board(board)

        key = (board, depth)
        if key in self._cache:
            return self._cache[key]

        empty = get_empty_cells(board)
        if not empty:
            return eval_board(board)

        n = len(empty)
        score = 0.0

        for r, c in empty:
            # 90% chance of tile 2 (rank 1)
            board_2 = place_tile(board, r, c, 1)
            score += 0.9 * self._max_node(board_2, depth)
            # 10% chance of tile 4 (rank 2)
            board_4 = place_tile(board, r, c, 2)
            score += 0.1 * self._max_node(board_4, depth)

        result = score / n
        self._cache[key] = result
        return result


# ── Agent interface ──

class ExpectimaxAgent:
    """Expectimax search agent that implements the same interface as DQNTrainer."""

    def __init__(self, max_depth: int = 3):
        self.search = ExpectimaxSearch(max_depth=max_depth)
        self.max_depth = max_depth

        # Compatibility attributes (no training for search agents)
        self.training = False
        self.metrics_history: list[dict] = []
        self.online_steps = 0
        self.epsilon = 0.0  # no exploration
        self._stop = False

    def select_action(self, state: np.ndarray, available_moves: list[int],
                       greedy: bool = False) -> int:
        """Select best move via expectimax search. `greedy` is ignored (always searches).

        state can be a 4x4 numpy board or a one-hot (16,4,4) tensor.
        """
        if state.ndim == 3 and state.shape == (16, 4, 4):
            # one-hot input: reconstruct board
            board_np = np.zeros((4, 4), dtype=int)
            for ch in range(1, 16):
                mask = state[ch] > 0.5
                board_np[mask] = 1 << ch
        elif state.ndim == 2 and state.shape == (4, 4):
            board_np = state
        else:
            raise ValueError(f"Unexpected state shape {state.shape}")

        board_int = board_to_int(board_np)
        direction, _ = self.search.best_move(board_int)
        if direction == -1:
            # Fallback: pick first available
            return available_moves[0] if available_moves else 0
        return direction

    def ai_play_game(self) -> list[dict]:
        """Play a full game using expectimax search. Returns move history."""
        game = Game2048()
        history = [{"board": game.board.tolist(), "score": 0, "action": None}]

        while not game.game_over:
            available = game.get_available_moves()
            if not available:
                break

            board_int = board_to_int(game.board)
            direction, _ = self.search.best_move(board_int)

            if direction == -1:
                break

            valid, score_gained = game.move(direction)
            if valid:
                history.append({
                    "board": game.board.tolist(),
                    "score": game.score,
                    "action": direction,
                    "action_name": Game2048.DIRECTIONS[direction],
                    "score_gained": score_gained,
                    "max_tile": game.get_max_tile(),
                })

        return history

    def ai_step(self, game: Game2048, online_learn: bool = False) -> dict | None:
        """Execute a single move using expectimax search."""
        available = game.get_available_moves()
        if not available or game.game_over:
            return None

        board_int = board_to_int(game.board)
        direction, expected_score = self.search.best_move(board_int)

        if direction == -1:
            return None

        valid, score_gained = game.move(direction)
        if not valid:
            return None

        self.online_steps += 1

        return {
            "action": direction,
            "action_name": Game2048.DIRECTIONS[direction],
            "score_gained": score_gained,
            "q_values": {Game2048.DIRECTIONS[d]: 0.0 for d in range(4)},
            "expected_heuristic": round(expected_score, 2),
            **game.get_state(),
        }

    def start_training(self, num_episodes, ws_manager, loop, on_complete=None):
        """Expectimax doesn't train — stub returning False."""
        return False

    def stop_training(self):
        self._stop = True
        self.training = False

    def get_status(self) -> dict:
        return {
            "training": False,
            "current_episode": 0,
            "total_episodes": 0,
            "epsilon": 0.0,
            "total_trained_episodes": 0,
            "recent_avg_score": 0,
            "recent_max_tile": 0,
            "recent_avg_loss": 0,
            "agent_type": "expectimax",
            "search_depth": self.max_depth,
        }

    def get_hints(self, game: Game2048) -> dict:
        """Return expectimax evaluation for all 4 directions on current board."""
        board_int = board_to_int(game.board)
        hints = self.search.evaluate_moves(board_int)
        valid_hints = [h for h in hints if h["valid"]]
        recommended = max(valid_hints, key=lambda h: h["heuristic_score"])["direction"] if valid_hints else -1
        return {
            "hints": hints,
            "recommended_direction": recommended,
        }

    def save_model(self, path: str = "model.pth"):
        """Save configuration (no weights for search agent)."""
        import json
        from pathlib import Path
        config = {
            "agent_type": "expectimax",
            "max_depth": self.max_depth,
            "metrics_history": self.metrics_history,
        }
        Path(path).write_text(json.dumps(config, indent=2))

    def load_model(self, path: str = "model.pth"):
        """Load configuration."""
        import json
        from pathlib import Path
        p = Path(path)
        if p.exists():
            config = json.loads(p.read_text())
            self.max_depth = config.get("max_depth", self.max_depth)
            self.search.max_depth = self.max_depth
            self.metrics_history = config.get("metrics_history", [])
