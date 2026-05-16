// Módulo do agente Expectimax para o jogo 2048.
//
// Implementa busca por árvore Expectimax com tabelas de lookup pré-computadas
// para avaliação rápida de heurísticas em cada linha/coluna.
//
// Baseado na abordagem descrita por nneonneo:
// https://stackoverflow.com/questions/22342854/what-is-the-optimal-algorithm-for-the-game-2048

use std::collections::HashMap;

// ─── Pesos heurísticos ────────────────────────────────────────────────────────

/// Bônus por célula vazia (incentiva manter espaço no tabuleiro)
const EMPTY_W: f64 = 270.0;
/// Bônus por par de peças adjacentes iguais (incentiva fusões possíveis)
const MERGE_W: f64 = 700.0;
/// Penalidade por não-monotonicidade (incentiva organização crescente/decrescente)
const MONO_W: f64 = 47.0;
/// Penalidade por diferença entre peças adjacentes (incentiva suavidade)
const SMOOTH_W: f64 = 10.0;

// ─── Tabelas de lookup pré-computadas ────────────────────────────────────────

/// Resultado de mover uma linha para a esquerda (linha codificada em 4 nybbles de 16 bits)
static MOVE_LEFT: once_cell::sync::Lazy<Vec<u16>> =
    once_cell::sync::Lazy::new(build_move_left_table);

/// Resultado de mover uma linha para a direita
static MOVE_RIGHT: once_cell::sync::Lazy<Vec<u16>> =
    once_cell::sync::Lazy::new(build_move_right_table);

/// Pontuação heurística para cada linha possível
static HEUR_SCORE: once_cell::sync::Lazy<Vec<f64>> =
    once_cell::sync::Lazy::new(build_heur_table);

/// Pontuação real (bônus de fusão) para cada linha possível
static MERGE_SCORE: once_cell::sync::Lazy<Vec<f64>> =
    once_cell::sync::Lazy::new(build_merge_score_table);

/// Empacota 4 nybbles (valores log2 das peças) em um inteiro de 16 bits.
fn pack_row(c0: u16, c1: u16, c2: u16, c3: u16) -> u16 {
    c0 | (c1 << 4) | (c2 << 8) | (c3 << 12)
}

/// Desempacota um inteiro de 16 bits em 4 nybbles.
fn unpack_row(row: u16) -> (u16, u16, u16, u16) {
    (row & 0xF, (row >> 4) & 0xF, (row >> 8) & 0xF, (row >> 12) & 0xF)
}

/// Inverte a ordem dos nybbles em uma linha (espelha horizontalmente).
fn reverse_row(row: u16) -> u16 {
    let (c0, c1, c2, c3) = unpack_row(row);
    pack_row(c3, c2, c1, c0)
}

/// Desliza e funde os nybbles de uma linha para a esquerda.
/// Os nybbles representam log2(valor_da_peça); 0 = vazio.
/// Retorna (nova_linha_empacotada, pontuação_de_fusão).
fn slide_left_nybbles(c0: u16, c1: u16, c2: u16, c3: u16) -> (u16, u32) {
    let tiles: Vec<u16> = [c0, c1, c2, c3].iter().copied().filter(|&v| v != 0).collect();
    let mut merged: Vec<u16> = Vec::new();
    let mut score = 0u32;
    let mut i = 0;

    while i < tiles.len() {
        if i + 1 < tiles.len() && tiles[i] == tiles[i + 1] {
            let new_val = tiles[i] + 1; // log2 +1 equivale a dobrar o valor
            merged.push(new_val);
            score += 1u32 << new_val; // pontuação real = 2^new_val
            i += 2;
        } else {
            merged.push(tiles[i]);
            i += 1;
        }
    }

    while merged.len() < 4 {
        merged.push(0);
    }

    (pack_row(merged[0], merged[1], merged[2], merged[3]), score)
}

/// Computa a pontuação heurística para uma linha de 4 nybbles.
fn compute_heuristic(c0: u16, c1: u16, c2: u16, c3: u16) -> f64 {
    let cells = [c0, c1, c2, c3];
    let mut score = 0.0f64;

    // Bônus por células vazias
    let empty = cells.iter().filter(|&&c| c == 0).count();
    score += empty as f64 * EMPTY_W;

    // Bônus por pares adjacentes iguais (fusões potenciais)
    for i in 0..3 {
        if cells[i] != 0 && cells[i] == cells[i + 1] {
            score += MERGE_W;
        }
    }

    // Penalidade por não-monotonicidade (recompensa sequências ordenadas)
    let mut mono_left = 0.0f64;
    let mut mono_right = 0.0f64;
    for i in 0..3 {
        if cells[i] > cells[i + 1] {
            mono_left += (cells[i] - cells[i + 1]) as f64 * cells[i] as f64;
        } else if cells[i + 1] > cells[i] {
            mono_right += (cells[i + 1] - cells[i]) as f64 * cells[i + 1] as f64;
        }
    }
    score -= MONO_W * mono_left.min(mono_right);

    // Penalidade por suavidade (penaliza grandes diferenças entre adjacentes)
    for i in 0..3 {
        if cells[i] != 0 && cells[i + 1] != 0 {
            score -= SMOOTH_W * (cells[i] as f64 - cells[i + 1] as f64).abs();
        }
    }

    score
}

/// Constrói a tabela de movimentos para a esquerda (65536 entradas).
fn build_move_left_table() -> Vec<u16> {
    let mut table = vec![0u16; 65536];
    for row in 0u16..=65535 {
        let (c0, c1, c2, c3) = unpack_row(row);
        let (new_row, _) = slide_left_nybbles(c0, c1, c2, c3);
        table[row as usize] = new_row;
    }
    table
}

/// Constrói a tabela de movimentos para a direita (65536 entradas).
fn build_move_right_table() -> Vec<u16> {
    let mut table = vec![0u16; 65536];
    for row in 0u16..=65535 {
        let rev = reverse_row(row);
        let (c0, c1, c2, c3) = unpack_row(rev);
        let (new_rev, _) = slide_left_nybbles(c0, c1, c2, c3);
        table[row as usize] = reverse_row(new_rev);
    }
    table
}

/// Constrói a tabela de pontuações heurísticas (65536 entradas).
fn build_heur_table() -> Vec<f64> {
    let mut table = vec![0.0f64; 65536];
    for row in 0u16..=65535 {
        let (c0, c1, c2, c3) = unpack_row(row);
        table[row as usize] = compute_heuristic(c0, c1, c2, c3);
    }
    table
}

/// Constrói a tabela de pontuações de fusão (65536 entradas).
fn build_merge_score_table() -> Vec<f64> {
    let mut table = vec![0.0f64; 65536];
    for row in 0u16..=65535 {
        let (c0, c1, c2, c3) = unpack_row(row);
        let (_, score) = slide_left_nybbles(c0, c1, c2, c3);
        table[row as usize] = score as f64;
    }
    table
}

// ─── Representação em bitboard ────────────────────────────────────────────────
// O tabuleiro é um u64: linha0 (bits 0-15) | linha1 (bits 16-31) | linha2 (bits 32-47) | linha3 (bits 48-63)
// Cada linha tem 4 nybbles de 4 bits representando log2(valor); 0 = vazio.

/// Converte uma grade 4x4 de valores reais para a representação em bitboard.
pub fn board_to_bitboard(board: &[[u32; 4]; 4]) -> u64 {
    let mut val = 0u64;
    for (i, row) in board.iter().enumerate() {
        for (j, &tile) in row.iter().enumerate() {
            let nybble = if tile > 0 { (tile as f64).log2() as u64 } else { 0 };
            val |= nybble << (16 * i + 4 * j);
        }
    }
    val
}

/// Extrai a linha i do bitboard como um inteiro de 16 bits.
fn get_row(board: u64, i: usize) -> u16 {
    ((board >> (16 * i)) & 0xFFFF) as u16
}

/// Define a linha i no bitboard.
fn set_row(board: u64, i: usize, row: u16) -> u64 {
    let mask = 0xFFFFu64 << (16 * i);
    (board & !mask) | ((row as u64) << (16 * i))
}

/// Extrai a coluna j como um inteiro de 16 bits (topo = nybble menos significativo).
fn get_col(board: u64, j: usize) -> u16 {
    let c0 = (board >> (4 * j)) & 0xF;
    let c1 = (board >> (16 + 4 * j)) & 0xF;
    let c2 = (board >> (32 + 4 * j)) & 0xF;
    let c3 = (board >> (48 + 4 * j)) & 0xF;
    pack_row(c0 as u16, c1 as u16, c2 as u16, c3 as u16)
}

/// Define a coluna j no bitboard a partir de um inteiro de 16 bits.
fn set_col(board: u64, j: usize, col: u16) -> u64 {
    let (c0, c1, c2, c3) = unpack_row(col);
    let mut b = board;
    for (i, c) in [c0, c1, c2, c3].iter().enumerate() {
        let shift = 16 * i + 4 * j;
        b = (b & !(0xFu64 << shift)) | ((*c as u64) << shift);
    }
    b
}

/// Aplica um movimento ao bitboard. Retorna (novo_bitboard, pontuação_ganha).
/// Direções: 0=cima, 1=direita, 2=baixo, 3=esquerda
pub fn move_bitboard(board: u64, direction: u8) -> (u64, u32) {
    let mut new_board = board;
    let mut score = 0u32;

    match direction {
        3 => {
            // Esquerda: aplica MOVE_LEFT em cada linha
            for i in 0..4 {
                let row = get_row(board, i);
                new_board = set_row(new_board, i, MOVE_LEFT[row as usize]);
                score += MERGE_SCORE[row as usize] as u32;
            }
        }
        1 => {
            // Direita: espelha, aplica MOVE_LEFT, espelha de volta
            for i in 0..4 {
                let row = get_row(board, i);
                new_board = set_row(new_board, i, MOVE_RIGHT[row as usize]);
                let rev = reverse_row(row);
                score += MERGE_SCORE[rev as usize] as u32;
            }
        }
        0 => {
            // Cima: opera nas colunas com MOVE_LEFT
            for j in 0..4 {
                let col = get_col(board, j);
                new_board = set_col(new_board, j, MOVE_LEFT[col as usize]);
                score += MERGE_SCORE[col as usize] as u32;
            }
        }
        2 => {
            // Baixo: opera nas colunas com MOVE_RIGHT
            for j in 0..4 {
                let col = get_col(board, j);
                new_board = set_col(new_board, j, MOVE_RIGHT[col as usize]);
                let rev = reverse_row(col);
                score += MERGE_SCORE[rev as usize] as u32;
            }
        }
        _ => {}
    }

    (new_board, score)
}

/// Calcula a pontuação heurística de um bitboard somando as heurísticas de todas as linhas e colunas.
pub fn eval_bitboard(board: u64) -> f64 {
    let mut score = 0.0f64;
    for i in 0..4 {
        score += HEUR_SCORE[get_row(board, i) as usize];
    }
    for j in 0..4 {
        score += HEUR_SCORE[get_col(board, j) as usize];
    }
    score
}

/// Retorna as posições (linha, coluna) de todas as células vazias no bitboard.
pub fn get_empty_cells(board: u64) -> Vec<(usize, usize)> {
    let mut cells = Vec::new();
    for i in 0..4 {
        for j in 0..4 {
            if (board >> (16 * i + 4 * j)) & 0xF == 0 {
                cells.push((i, j));
            }
        }
    }
    cells
}

/// Coloca uma peça (pelo seu rank log2) na posição (linha, col) do bitboard.
pub fn place_tile(board: u64, row: usize, col: usize, tile_rank: u64) -> u64 {
    let shift = 16 * row + 4 * col;
    board | (tile_rank << shift)
}

// ─── Busca Expectimax ─────────────────────────────────────────────────────────

/// Implementa a busca Expectimax para o 2048.
/// Alterna entre nós de maximização (escolha do jogador) e nós de expectativa (peças aleatórias).
pub struct ExpectimaxSearch {
    /// Profundidade máxima da árvore de busca
    pub max_depth: usize,
    /// Cache de avaliações para evitar recálculo de estados repetidos
    cache: HashMap<(u64, usize), f64>,
}

impl ExpectimaxSearch {
    /// Cria um novo buscador com a profundidade máxima especificada.
    pub fn new(max_depth: usize) -> Self {
        // Força a inicialização das tabelas de lookup ao criar o buscador
        let _ = &*MOVE_LEFT;
        let _ = &*MOVE_RIGHT;
        let _ = &*HEUR_SCORE;
        let _ = &*MERGE_SCORE;

        ExpectimaxSearch {
            max_depth,
            cache: HashMap::new(),
        }
    }

    /// Limpa o cache de avaliações (deve ser chamado antes de cada busca).
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }

    /// Encontra o melhor movimento para o estado atual do tabuleiro.
    /// Retorna (direção, pontuação_esperada). Direção -1 indica sem movimentos válidos.
    pub fn best_move(&mut self, board: u64) -> (i8, f64) {
        self.clear_cache();
        let mut best_dir = -1i8;
        let mut best_score = f64::NEG_INFINITY;

        for d in 0..4u8 {
            let (new_board, _) = move_bitboard(board, d);
            if new_board == board {
                continue; // movimento inválido (tabuleiro não mudou)
            }
            let score = self.expect_node(new_board, self.max_depth - 1);
            if score > best_score {
                best_score = score;
                best_dir = d as i8;
            }
        }

        (best_dir, best_score)
    }

    /// Avalia os 4 movimentos possíveis e retorna a pontuação heurística de cada um.
    pub fn evaluate_moves(&mut self, board: u64) -> Vec<MoveHint> {
        self.clear_cache();
        let mut hints = Vec::new();
        for d in 0..4u8 {
            let (new_board, move_score) = move_bitboard(board, d);
            if new_board == board {
                hints.push(MoveHint {
                    direction: d,
                    direction_name: crate::game::DIRECTION_NAMES[d as usize].to_string(),
                    valid: false,
                    heuristic_score: None,
                    move_score: 0,
                });
            } else {
                let score = self.expect_node(new_board, self.max_depth - 1);
                hints.push(MoveHint {
                    direction: d,
                    direction_name: crate::game::DIRECTION_NAMES[d as usize].to_string(),
                    valid: true,
                    heuristic_score: Some((score * 100.0).round() / 100.0),
                    move_score,
                });
            }
        }
        hints
    }

    /// Nó de maximização: escolhe o movimento que maximiza a pontuação esperada.
    fn max_node(&mut self, board: u64, depth: usize) -> f64 {
        let mut best = f64::NEG_INFINITY;
        for d in 0..4u8 {
            let (new_board, _) = move_bitboard(board, d);
            if new_board == board {
                continue;
            }
            let score = self.expect_node(new_board, depth - 1);
            if score > best {
                best = score;
            }
        }
        if best == f64::NEG_INFINITY {
            eval_bitboard(board) // sem movimentos → avalia diretamente
        } else {
            best
        }
    }

    /// Nó de expectativa: pondera as possíveis posições de nova peça pela probabilidade.
    /// 90% de chance de peça 2 (rank 1), 10% de chance de peça 4 (rank 2).
    fn expect_node(&mut self, board: u64, depth: usize) -> f64 {
        if depth == 0 {
            return eval_bitboard(board);
        }

        let key = (board, depth);
        if let Some(&cached) = self.cache.get(&key) {
            return cached;
        }

        let empty = get_empty_cells(board);
        if empty.is_empty() {
            return eval_bitboard(board);
        }

        let n = empty.len() as f64;
        let mut score = 0.0f64;

        for (r, c) in &empty {
            // 90% de chance de aparecer um 2 (rank=1)
            let board_2 = place_tile(board, *r, *c, 1);
            score += 0.9 * self.max_node(board_2, depth);

            // 10% de chance de aparecer um 4 (rank=2)
            let board_4 = place_tile(board, *r, *c, 2);
            score += 0.1 * self.max_node(board_4, depth);
        }

        let result = score / n;
        self.cache.insert(key, result);
        result
    }
}

// ─── Agente Expectimax ────────────────────────────────────────────────────────

/// Agente que usa busca Expectimax para jogar o 2048.
/// Não requer treinamento; avalia o estado atual por busca em árvore.
pub struct ExpectimaxAgent {
    pub search: ExpectimaxSearch,
    pub max_depth: usize,
}

impl ExpectimaxAgent {
    /// Cria um novo agente Expectimax com a profundidade de busca especificada.
    pub fn new(max_depth: usize) -> Self {
        ExpectimaxAgent {
            search: ExpectimaxSearch::new(max_depth),
            max_depth,
        }
    }

    /// Determina o melhor movimento para o estado atual do jogo.
    /// Retorna a direção escolhida (0-3) ou None se não há movimentos válidos.
    pub fn select_action(&mut self, board: &[[u32; 4]; 4]) -> Option<u8> {
        let bitboard = board_to_bitboard(board);
        let (dir, _) = self.search.best_move(bitboard);
        if dir == -1 {
            None
        } else {
            Some(dir as u8)
        }
    }

    /// Retorna avaliação Expectimax para os 4 movimentos do estado atual.
    pub fn get_hints(&mut self, game: &crate::game::Game2048) -> serde_json::Value {
        let bitboard = board_to_bitboard(&game.board);
        let hints = self.search.evaluate_moves(bitboard);
        let recommended = hints.iter().filter(|h| h.valid).max_by(|a, b| {
            a.heuristic_score.partial_cmp(&b.heuristic_score).unwrap()
        }).map(|h| h.direction).unwrap_or(0);
        serde_json::json!({
            "hints": hints,
            "recommended_direction": recommended,
        })
    }

    /// Joga uma partida completa usando busca Expectimax.
    /// Retorna o histórico de movimentos (board + pontuação em cada passo).
    pub fn ai_play_game(&mut self) -> Vec<PlayHistoryEntry> {
        let mut game = crate::game::Game2048::new();
        let mut history = vec![PlayHistoryEntry {
            board: game.board,
            score: 0,
            action: None,
            action_name: None,
            score_gained: None,
            max_tile: Some(game.max_tile()),
        }];

        while !game.game_over {
            let available = game.get_available_moves();
            if available.is_empty() {
                break;
            }

            let bitboard = board_to_bitboard(&game.board);
            let (dir, _) = self.search.best_move(bitboard);

            if dir == -1 {
                break;
            }

            let direction = dir as u8;
            let (valid, score_gained) = game.do_move(direction);
            if valid {
                history.push(PlayHistoryEntry {
                    board: game.board,
                    score: game.score,
                    action: Some(direction),
                    action_name: Some(crate::game::DIRECTION_NAMES[direction as usize].to_string()),
                    score_gained: Some(score_gained),
                    max_tile: Some(game.max_tile()),
                });
            }
        }

        history
    }
}

/// Converte um bitboard de volta para uma grade 4x4 de valores reais.
pub fn bitboard_to_board(board: u64) -> [[u32; 4]; 4] {
    let mut result = [[0u32; 4]; 4];
    for (i, row) in result.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            let nybble = (board >> (16 * i + 4 * j)) & 0xF;
            *cell = if nybble > 0 { 1u32 << nybble } else { 0 };
        }
    }
    result
}

/// Dica de movimento com pontuação heurística.
#[derive(Debug, serde::Serialize)]
pub struct MoveHint {
    pub direction: u8,
    pub direction_name: String,
    pub valid: bool,
    pub heuristic_score: Option<f64>,
    pub move_score: u32,
}

/// Resultado de um único passo do agente.
#[derive(Debug, serde::Serialize)]
pub struct StepResult {
    pub action: u8,
    pub action_name: String,
    pub score_gained: u32,
    pub expected_heuristic: f64,
    #[serde(flatten)]
    pub state: crate::game::GameState,
}

/// Entrada no histórico de uma partida jogada pelo agente.
#[derive(Debug, serde::Serialize)]
pub struct PlayHistoryEntry {
    pub board: [[u32; 4]; 4],
    pub score: u32,
    pub action: Option<u8>,
    pub action_name: Option<String>,
    pub score_gained: Option<u32>,
    pub max_tile: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lookup_tables_have_correct_lengths() {
        assert_eq!(MOVE_LEFT.len(), 65536);
        assert_eq!(MOVE_RIGHT.len(), 65536);
        assert_eq!(HEUR_SCORE.len(), 65536);
        assert_eq!(MERGE_SCORE.len(), 65536);
    }

    #[test]
    fn test_board_to_bitboard_roundtrip() {
        let board = [
            [2, 4, 8, 16],
            [32, 64, 128, 256],
            [512, 1024, 2048, 4096],
            [8192, 16384, 32768, 0],
        ];
        let bitboard = board_to_bitboard(&board);
        let recovered = bitboard_to_board(bitboard);
        assert_eq!(board, recovered);
    }

    #[test]
    fn test_move_board_left_known_state() {
        // Tabuleiro: linha 0 = [2, 2, 0, 0] → após mover esquerda = [4, 0, 0, 0]
        let board = [
            [2, 2, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ];
        let bitboard = board_to_bitboard(&board);
        let (new_bitboard, score) = move_bitboard(bitboard, 3); // left
        let new_board = bitboard_to_board(new_bitboard);
        assert_eq!(new_board[0][0], 4);
        assert_eq!(new_board[0][1], 0);
        assert_eq!(score, 4);
    }

    #[test]
    fn test_eval_board_returns_finite() {
        let board = [
            [2, 4, 8, 16],
            [32, 64, 128, 256],
            [512, 1024, 2048, 4096],
            [8192, 16384, 32768, 65536],
        ];
        let bitboard = board_to_bitboard(&board);
        let score = eval_bitboard(bitboard);
        assert!(score.is_finite());
    }

    #[test]
    fn test_best_move_returns_valid_for_non_terminal() {
        let mut search = ExpectimaxSearch::new(2);
        let board = [
            [2, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ];
        let bitboard = board_to_bitboard(&board);
        let (dir, score) = search.best_move(bitboard);
        assert!(dir >= 0 && dir <= 3, "dir deve ser 0-3, foi {}", dir);
        assert!(score.is_finite());
    }

    #[test]
    fn test_best_move_returns_minus_one_for_terminal() {
        let mut search = ExpectimaxSearch::new(2);
        let board = [
            [2, 4, 2, 4],
            [4, 2, 4, 2],
            [2, 4, 2, 4],
            [4, 2, 4, 2],
        ];
        let bitboard = board_to_bitboard(&board);
        let (dir, _) = search.best_move(bitboard);
        assert_eq!(dir, -1);
    }

    #[test]
    fn test_transposition_cache_is_used() {
        let mut search = ExpectimaxSearch::new(3);
        let board = [
            [2, 0, 2, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
            [0, 0, 0, 0],
        ];
        let bitboard = board_to_bitboard(&board);
        let _ = search.best_move(bitboard);
        let cache_size = search.cache.len();
        assert!(cache_size > 0, "Cache deve ter sido populado");

        // Segunda busca com o mesmo estado deve reutilizar o cache
        let _ = search.best_move(bitboard);
        assert_eq!(search.cache.len(), cache_size, "Cache não deve crescer se limpo antes");
    }
}
