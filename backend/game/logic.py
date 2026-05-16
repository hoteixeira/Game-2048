"""Pure 2048 game engine."""

import random
import numpy as np


class Game2048:
    DIRECTIONS = {0: "up", 1: "right", 2: "down", 3: "left"}

    def __init__(self):
        self.board = np.zeros((4, 4), dtype=int)
        self.score = 0
        self.game_over = False
        self._spawn_tile()
        self._spawn_tile()

    def _spawn_tile(self):
        empty = list(zip(*np.where(self.board == 0)))
        if empty:
            r, c = random.choice(empty)
            self.board[r, c] = 2 if random.random() < 0.9 else 4

    def _slide_and_merge(self, row: np.ndarray) -> tuple[np.ndarray, int]:
        """Slide a single row to the left and merge tiles. Returns (new_row, score)."""
        # Remove zeros
        tiles = row[row != 0]
        merged = []
        score = 0
        skip = False
        for i in range(len(tiles)):
            if skip:
                skip = False
                continue
            if i + 1 < len(tiles) and tiles[i] == tiles[i + 1]:
                val = tiles[i] * 2
                merged.append(val)
                score += val
                skip = True
            else:
                merged.append(tiles[i])
        # Pad with zeros
        result = np.zeros(4, dtype=int)
        for i, v in enumerate(merged):
            result[i] = v
        return result, score

    def _transform(self, board: np.ndarray, direction: int) -> np.ndarray:
        """Transform board so that sliding left = sliding in the given direction."""
        if direction == 0:    # up
            return board.T.copy()
        elif direction == 1:  # right
            return np.fliplr(board).copy()
        elif direction == 2:  # down
            return np.fliplr(board.T).copy()
        else:                 # left
            return board.copy()

    def _untransform(self, board: np.ndarray, direction: int) -> np.ndarray:
        """Reverse the transform."""
        if direction == 0:    # up
            return board.T.copy()
        elif direction == 1:  # right
            return np.fliplr(board).copy()
        elif direction == 2:  # down
            return np.fliplr(board).T.copy()
        else:                 # left
            return board.copy()

    def move(self, direction: int) -> tuple[bool, int]:
        """Execute a move. Returns (valid_move, score_gained)."""
        if self.game_over:
            return False, 0

        old_board = self.board.copy()
        score_gained = 0

        # Transform board so we always merge "left"
        transformed = self._transform(self.board, direction)
        new_board = np.zeros_like(transformed)
        for i in range(4):
            new_board[i], row_score = self._slide_and_merge(transformed[i])
            score_gained += row_score
        # Transform back
        self.board = self._untransform(new_board, direction)

        if np.array_equal(old_board, self.board):
            return False, 0

        score_gained = int(score_gained)
        self.score += score_gained
        self._spawn_tile()
        self.game_over = self._check_game_over()
        return True, score_gained

    def _check_game_over(self) -> bool:
        if 0 in self.board:
            return False
        for i in range(4):
            for j in range(4):
                val = self.board[i, j]
                if j + 1 < 4 and val == self.board[i, j + 1]:
                    return False
                if i + 1 < 4 and val == self.board[i + 1, j]:
                    return False
        return True

    def get_available_moves(self) -> list[int]:
        moves = []
        for d in range(4):
            transformed = self._transform(self.board, d)
            changed = False
            for i in range(4):
                row = transformed[i]
                tiles = row[row != 0]
                # Rebuild row to compare
                merged = []
                skip = False
                for k in range(len(tiles)):
                    if skip:
                        skip = False
                        continue
                    if k + 1 < len(tiles) and tiles[k] == tiles[k + 1]:
                        merged.append(tiles[k] * 2)
                        skip = True
                    else:
                        merged.append(tiles[k])
                result = np.zeros(4, dtype=int)
                for k, v in enumerate(merged):
                    result[k] = v
                if not np.array_equal(row, result):
                    changed = True
                    break
            if changed:
                moves.append(d)
        return moves

    def get_max_tile(self) -> int:
        return int(self.board.max())

    def get_empty_count(self) -> int:
        return int(np.sum(self.board == 0))

    def to_onehot(self) -> np.ndarray:
        """Convert board to one-hot encoding of shape (16, 4, 4)."""
        onehot = np.zeros((16, 4, 4), dtype=np.float32)
        mask_zero = self.board == 0
        onehot[0] = mask_zero.astype(np.float32)
        nonzero = self.board[~mask_zero]
        if nonzero.size > 0:
            rows, cols = np.where(~mask_zero)
            channels = np.log2(nonzero).astype(int)
            valid = channels < 16
            onehot[channels[valid], rows[valid], cols[valid]] = 1.0
        return onehot

    def get_state(self) -> dict:
        return {
            "board": self.board.tolist(),
            "score": int(self.score),
            "game_over": bool(self.game_over),
            "max_tile": int(self.get_max_tile()),
            "available_moves": self.get_available_moves(),
        }

    def clone(self) -> "Game2048":
        g = Game2048.__new__(Game2048)
        g.board = self.board.copy()
        g.score = self.score
        g.game_over = self.game_over
        return g
