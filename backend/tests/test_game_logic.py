import numpy as np
import pytest
from game.logic import Game2048


def test_game_creation():
    game = Game2048()
    assert game.board.shape == (4, 4)
    assert game.score == 0
    assert not game.game_over
    # Should have exactly 2 tiles
    assert np.count_nonzero(game.board) == 2


def test_slide_and_merge():
    game = Game2048()
    row = np.array([2, 2, 0, 0])
    new_row, score = game._slide_and_merge(row)
    assert np.array_equal(new_row, np.array([4, 0, 0, 0]))
    assert score == 4

    row = np.array([2, 2, 4, 4])
    new_row, score = game._slide_and_merge(row)
    assert np.array_equal(new_row, np.array([4, 8, 0, 0]))
    assert score == 12

    row = np.array([0, 0, 0, 0])
    new_row, score = game._slide_and_merge(row)
    assert np.array_equal(new_row, np.array([0, 0, 0, 0]))
    assert score == 0


def test_move_left():
    game = Game2048()
    game.board = np.array([
        [2, 2, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    old_score = game.score
    valid, score_gained = game.move(3)  # left
    assert valid
    assert score_gained == 4
    assert game.board[0, 0] == 4
    assert game.score == old_score + 4


def test_move_right():
    game = Game2048()
    game.board = np.array([
        [0, 0, 2, 2],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    valid, score_gained = game.move(1)  # right
    assert valid
    assert score_gained == 4
    assert game.board[0, 3] == 4


def test_move_up():
    game = Game2048()
    game.board = np.array([
        [2, 0, 0, 0],
        [2, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    valid, score_gained = game.move(0)  # up
    assert valid
    assert score_gained == 4
    assert game.board[0, 0] == 4


def test_move_down():
    game = Game2048()
    game.board = np.array([
        [2, 0, 0, 0],
        [0, 0, 0, 0],
        [2, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    valid, score_gained = game.move(2)  # down
    assert valid
    assert score_gained == 4
    assert game.board[3, 0] == 4


def test_invalid_move():
    game = Game2048()
    game.board = np.array([
        [2, 4, 2, 4],
        [4, 2, 4, 2],
        [2, 4, 2, 4],
        [4, 2, 4, 2],
    ])
    old_board = game.board.copy()
    valid, score_gained = game.move(3)  # left (no change)
    assert not valid
    assert score_gained == 0
    assert np.array_equal(game.board, old_board)


def test_game_over():
    game = Game2048()
    game.board = np.array([
        [2, 4, 2, 4],
        [4, 2, 4, 2],
        [2, 4, 2, 4],
        [4, 2, 4, 2],
    ])
    assert game._check_game_over()


def test_game_not_over():
    game = Game2048()
    game.board = np.array([
        [2, 4, 2, 4],
        [4, 2, 4, 2],
        [2, 4, 2, 4],
        [4, 2, 4, 4],
    ])
    assert not game._check_game_over()


def test_available_moves():
    game = Game2048()
    game.board = np.array([
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 2],
    ])
    moves = game.get_available_moves()
    assert 3 in moves  # left
    assert 0 in moves  # up


def test_onehot_encoding():
    game = Game2048()
    game.board = np.array([
        [0, 2, 0, 4],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    onehot = game.to_onehot()
    assert onehot.shape == (16, 4, 4)
    assert onehot[0, 0, 0] == 1.0  # empty
    assert onehot[1, 0, 1] == 1.0  # 2
    assert onehot[2, 0, 3] == 1.0  # 4


def test_clone():
    game = Game2048()
    game.board[0, 0] = 128
    game.score = 100
    clone = game.clone()
    assert np.array_equal(clone.board, game.board)
    assert clone.score == game.score
    assert clone.game_over == game.game_over
    # Should be independent
    clone.board[0, 0] = 256
    assert game.board[0, 0] == 128
