import numpy as np
import pytest
from agent.expectimax import (
    board_to_int,
    int_to_board,
    move_board,
    eval_board,
    get_empty_cells,
    place_tile,
    ExpectimaxAgent,
)
from game.logic import Game2048


def test_board_to_int_and_back():
    board = np.array([
        [2, 4, 0, 8],
        [16, 0, 32, 64],
        [0, 0, 0, 0],
        [128, 256, 512, 1024],
    ])
    val = board_to_int(board)
    reconstructed = int_to_board(val)
    assert np.array_equal(board, reconstructed)


def test_move_tables_left():
    board = np.array([
        [2, 2, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    val = board_to_int(board)
    new_val, score = move_board(val, 3)  # left
    assert score == 4
    new_board = int_to_board(new_val)
    assert new_board[0, 0] == 4


def test_move_tables_right():
    board = np.array([
        [0, 0, 2, 2],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    val = board_to_int(board)
    new_val, score = move_board(val, 1)  # right
    assert score == 4
    new_board = int_to_board(new_val)
    assert new_board[0, 3] == 4


def test_move_tables_up():
    board = np.array([
        [2, 0, 0, 0],
        [2, 0, 0, 0],
        [0, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    val = board_to_int(board)
    new_val, score = move_board(val, 0)  # up
    assert score == 4
    new_board = int_to_board(new_val)
    assert new_board[0, 0] == 4


def test_move_tables_down():
    board = np.array([
        [2, 0, 0, 0],
        [0, 0, 0, 0],
        [2, 0, 0, 0],
        [0, 0, 0, 0],
    ])
    val = board_to_int(board)
    new_val, score = move_board(val, 2)  # down
    assert score == 4
    new_board = int_to_board(new_val)
    assert new_board[3, 0] == 4


def test_heuristic_evaluation():
    board = np.array([
        [2, 4, 8, 16],
        [32, 64, 128, 256],
        [512, 1024, 2, 4],
        [8, 16, 32, 64],
    ])
    val = board_to_int(board)
    score = eval_board(val)
    assert isinstance(score, float)


def test_expectimax_search_returns_valid_direction():
    game = Game2048()
    agent = ExpectimaxAgent(max_depth=2)
    # Should return a valid direction for a non-terminal board
    direction, expected_score = agent.search.best_move(board_to_int(game.board))
    assert direction in [0, 1, 2, 3]


def test_expectimax_agent_interfaces():
    agent = ExpectimaxAgent(max_depth=2)
    assert hasattr(agent, "save_model")
    assert hasattr(agent, "load_model")
    assert hasattr(agent, "ai_step")
    assert hasattr(agent, "ai_play_game")
    assert hasattr(agent, "get_status")
    assert hasattr(agent, "start_training")
    assert hasattr(agent, "stop_training")


def test_expectimax_agent_status():
    agent = ExpectimaxAgent(max_depth=3)
    status = agent.get_status()
    assert status["agent_type"] == "expectimax"
    assert status["search_depth"] == 3
    assert not status["training"]


def test_expectimax_save_load(tmp_path):
    agent = ExpectimaxAgent(max_depth=4)
    path = str(tmp_path / "model.json")
    agent.save_model(path)

    agent2 = ExpectimaxAgent(max_depth=2)
    agent2.load_model(path)
    assert agent2.max_depth == 4
    assert agent2.search.max_depth == 4
