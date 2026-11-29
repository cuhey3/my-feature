use crate::games::connect4_feature::board::Connect4Board;
use my_feature_core::drawer::DrawableData;
use std::any::Any;

#[derive(Clone)]
pub struct Connect4DrawableData {
    connect4_board: Connect4Board,
}

impl Connect4DrawableData {
    pub fn new() -> Connect4DrawableData {
        Connect4DrawableData {
            connect4_board: Connect4Board::new(),
        }
    }

    pub fn get_board_exp(&self) -> Vec<Vec<usize>> {
        self.connect4_board
            .get_board()
            .iter()
            .map(|row| row.iter().map(|col| *col as usize).collect())
            .collect()
    }

    pub fn get_board(&self) -> &Connect4Board {
        &self.connect4_board
    }

    pub fn get_mut_board(&mut self) -> &mut Connect4Board {
        &mut self.connect4_board
    }
}

impl DrawableData for Connect4DrawableData {
    fn get_signature(&self) -> String {
        "Connect4DrawableData".to_owned()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Default for Connect4DrawableData {
    fn default() -> Self {
        Self::new()
    }
}
