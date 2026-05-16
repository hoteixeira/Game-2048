// Módulo de lógica pura do jogo 2048.
// Implementa o tabuleiro 4x4, movimentos, fusão de peças e detecção de fim de jogo.

use rand::Rng;
use serde::{Deserialize, Serialize};

/// Direções possíveis de movimento no jogo 2048.
/// 0 = cima, 1 = direita, 2 = baixo, 3 = esquerda
pub const DIRECTION_NAMES: [&str; 4] = ["up", "right", "down", "left"];

/// Representa o estado completo de um jogo 2048.
/// O tabuleiro é uma grade 4x4 de inteiros (0 = vazio).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game2048 {
    /// Grade 4x4 com os valores das peças (potências de 2)
    pub board: [[u32; 4]; 4],
    /// Pontuação acumulada da partida
    pub score: u32,
    /// Indica se o jogo terminou (sem movimentos válidos)
    pub game_over: bool,
}

impl Default for Game2048 {
    fn default() -> Self {
        Self::new()
    }
}

impl Game2048 {
    /// Cria um novo jogo com tabuleiro vazio e duas peças iniciais aleatórias.
    pub fn new() -> Self {
        let mut g = Game2048 {
            board: [[0; 4]; 4],
            score: 0,
            game_over: false,
        };
        g.spawn_tile();
        g.spawn_tile();
        g
    }

    /// Adiciona uma nova peça aleatória em uma célula vazia.
    /// 90% de chance de ser 2, 10% de chance de ser 4.
    pub fn spawn_tile(&mut self) {
        let mut rng = rand::thread_rng();
        let empty: Vec<(usize, usize)> = (0..4)
            .flat_map(|r| (0..4).map(move |c| (r, c)))
            .filter(|&(r, c)| self.board[r][c] == 0)
            .collect();

        if let Some(&(r, c)) = empty.get(rng.gen_range(0..empty.len().max(1))) {
            self.board[r][c] = if rng.gen::<f32>() < 0.9 { 2 } else { 4 };
        }
    }

    /// Desliza e funde uma fileira para a esquerda.
    /// Retorna a nova fileira e a pontuação ganha com as fusões.
    fn slide_and_merge(row: &[u32; 4]) -> ([u32; 4], u32) {
        // Remove os zeros, compactando as peças à esquerda
        let tiles: Vec<u32> = row.iter().copied().filter(|&v| v != 0).collect();
        let mut merged = Vec::new();
        let mut score = 0u32;
        let mut i = 0;

        while i < tiles.len() {
            // Verifica se a próxima peça é igual para fundir
            if i + 1 < tiles.len() && tiles[i] == tiles[i + 1] {
                let val = tiles[i] * 2;
                merged.push(val);
                score += val;
                i += 2; // pula as duas peças fundidas
            } else {
                merged.push(tiles[i]);
                i += 1;
            }
        }

        // Preenche com zeros até completar 4 células
        let mut result = [0u32; 4];
        for (k, &v) in merged.iter().enumerate().take(4) {
            result[k] = v;
        }
        (result, score)
    }

    /// Transpõe a grade 4x4 (linhas viram colunas e vice-versa).
    fn transpose(board: &[[u32; 4]; 4]) -> [[u32; 4]; 4] {
        let mut t = [[0u32; 4]; 4];
        for r in 0..4 {
            for c in 0..4 {
                t[c][r] = board[r][c];
            }
        }
        t
    }

    /// Inverte horizontalmente cada linha da grade.
    fn flip_lr(board: &[[u32; 4]; 4]) -> [[u32; 4]; 4] {
        let mut f = *board;
        for row in f.iter_mut() {
            row.reverse();
        }
        f
    }

    /// Executa um movimento na direção especificada.
    /// Retorna (movimento_válido, pontuação_ganha).
    /// Um movimento é inválido se o tabuleiro não muda.
    pub fn do_move(&mut self, direction: u8) -> (bool, u32) {
        if self.game_over {
            return (false, 0);
        }

        let old_board = self.board;
        let mut score_gained = 0u32;

        // Transforma o tabuleiro para que possamos sempre deslizar para a esquerda
        let transformed = match direction {
            0 => Self::transpose(&self.board),             // cima → transpõe
            1 => Self::flip_lr(&self.board),               // direita → espelha
            2 => Self::flip_lr(&Self::transpose(&self.board)), // baixo → transpõe + espelha
            _ => self.board,                               // esquerda → sem transformação
        };

        // Aplica slide_and_merge em cada linha
        let mut new_board = [[0u32; 4]; 4];
        for i in 0..4 {
            let (new_row, row_score) = Self::slide_and_merge(&transformed[i]);
            new_board[i] = new_row;
            score_gained += row_score;
        }

        // Desfaz a transformação
        self.board = match direction {
            0 => Self::transpose(&new_board),
            1 => Self::flip_lr(&new_board),
            2 => Self::transpose(&Self::flip_lr(&new_board)),
            _ => new_board,
        };

        // Verifica se o tabuleiro mudou de fato
        if self.board == old_board {
            self.board = old_board;
            return (false, 0);
        }

        self.score += score_gained;
        self.spawn_tile();
        self.game_over = self.check_game_over();
        (true, score_gained)
    }

    /// Verifica se o jogo terminou (nenhuma jogada possível).
    /// O jogo acaba quando não há células vazias e nenhuma fusão adjacente é possível.
    pub fn check_game_over(&self) -> bool {
        // Se há célula vazia, o jogo continua
        if self.board.iter().flatten().any(|&v| v == 0) {
            return false;
        }
        // Verifica fusões horizontais possíveis
        for r in 0..4 {
            for c in 0..3 {
                if self.board[r][c] == self.board[r][c + 1] {
                    return false;
                }
            }
        }
        // Verifica fusões verticais possíveis
        for r in 0..3 {
            for c in 0..4 {
                if self.board[r][c] == self.board[r + 1][c] {
                    return false;
                }
            }
        }
        true
    }

    /// Retorna a lista de direções que resultam em um tabuleiro diferente.
    pub fn get_available_moves(&self) -> Vec<u8> {
        (0..4u8)
            .filter(|&d| {
                let mut clone = self.clone();
                let (valid, _) = clone.do_move(d);
                valid
            })
            .collect()
    }

    /// Retorna o valor da peça de maior valor no tabuleiro.
    pub fn max_tile(&self) -> u32 {
        self.board.iter().flatten().copied().max().unwrap_or(0)
    }

    /// Constrói o DTO de estado do jogo para a API.
    pub fn get_state(&self) -> GameState {
        GameState {
            board: self.board,
            score: self.score,
            game_over: self.game_over,
            max_tile: self.max_tile(),
            available_moves: self.get_available_moves(),
        }
    }
}

/// DTO de resposta da API com o estado atual do jogo.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GameState {
    pub board: [[u32; 4]; 4],
    pub score: u32,
    pub game_over: bool,
    pub max_tile: u32,
    pub available_moves: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_game_has_two_tiles() {
        let game = Game2048::new();
        let tile_count = game.board.iter().flatten().filter(|&&v| v != 0).count();
        assert_eq!(tile_count, 2, "Novo jogo deve ter exatamente 2 peças");
    }

    #[test]
    fn test_new_game_not_over() {
        let game = Game2048::new();
        assert!(!game.game_over);
    }

    #[test]
    fn test_move_left_merge_and_score() {
        let mut game = Game2048 {
            board: [
                [2, 2, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
            ],
            score: 0,
            game_over: false,
        };
        let (valid, score) = game.do_move(3); // left
        assert!(valid);
        assert_eq!(score, 4);
        assert_eq!(game.board[0][0], 4);
    }

    #[test]
    fn test_move_right_merge() {
        let mut game = Game2048 {
            board: [
                [0, 0, 2, 2],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
            ],
            score: 0,
            game_over: false,
        };
        let (valid, score) = game.do_move(1); // right
        assert!(valid);
        assert_eq!(score, 4);
        assert_eq!(game.board[0][3], 4);
    }

    #[test]
    fn test_move_up_merge() {
        let mut game = Game2048 {
            board: [
                [2, 0, 0, 0],
                [2, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
            ],
            score: 0,
            game_over: false,
        };
        let (valid, score) = game.do_move(0); // up
        assert!(valid);
        assert_eq!(score, 4);
        assert_eq!(game.board[0][0], 4);
    }

    #[test]
    fn test_move_down_merge() {
        let mut game = Game2048 {
            board: [
                [0, 0, 0, 0],
                [0, 0, 0, 0],
                [2, 0, 0, 0],
                [2, 0, 0, 0],
            ],
            score: 0,
            game_over: false,
        };
        let (valid, score) = game.do_move(2); // down
        assert!(valid);
        assert_eq!(score, 4);
        assert_eq!(game.board[3][0], 4);
    }

    #[test]
    fn test_invalid_move_does_nothing() {
        let mut game = Game2048 {
            board: [
                [2, 4, 8, 16],
                [32, 64, 128, 256],
                [512, 1024, 2048, 4096],
                [8192, 16384, 32768, 65536],
            ],
            score: 0,
            game_over: false,
        };
        let old_board = game.board;
        let (valid, score) = game.do_move(3); // left (não muda nada)
        assert!(!valid);
        assert_eq!(score, 0);
        assert_eq!(game.board, old_board);
    }

    #[test]
    fn test_game_over_detection() {
        let game = Game2048 {
            board: [
                [2, 4, 2, 4],
                [4, 2, 4, 2],
                [2, 4, 2, 4],
                [4, 2, 4, 2],
            ],
            score: 0,
            game_over: false,
        };
        assert!(game.check_game_over());
    }

    #[test]
    fn test_not_game_over_when_empty_cells() {
        let game = Game2048 {
            board: [
                [2, 4, 2, 4],
                [4, 2, 4, 2],
                [2, 4, 2, 4],
                [4, 2, 4, 0],
            ],
            score: 0,
            game_over: false,
        };
        assert!(!game.check_game_over());
    }

    #[test]
    fn test_not_game_over_when_merge_possible() {
        let game = Game2048 {
            board: [
                [2, 2, 4, 8],
                [4, 8, 16, 32],
                [64, 128, 256, 512],
                [1024, 2048, 4096, 8192],
            ],
            score: 0,
            game_over: false,
        };
        assert!(!game.check_game_over());
    }

    #[test]
    fn test_available_moves_excludes_invalid() {
        let game = Game2048 {
            board: [
                [2, 4, 2, 4],
                [4, 2, 4, 2],
                [2, 4, 2, 4],
                [4, 2, 4, 2],
            ],
            score: 0,
            game_over: false,
        };
        let moves = game.get_available_moves();
        assert!(moves.is_empty());
    }

    #[test]
    fn test_available_moves_includes_valid() {
        let game = Game2048 {
            board: [
                [2, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
                [0, 0, 0, 0],
            ],
            score: 0,
            game_over: false,
        };
        let moves = game.get_available_moves();
        assert!(!moves.is_empty());
        // Com uma peça no canto superior esquerdo, só é possível mover para baixo (2) ou direita (1)
        assert!(moves.contains(&1));
        assert!(moves.contains(&2));
    }
}
