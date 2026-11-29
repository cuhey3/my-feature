use my_feature_core::feature::FeatureInput;

#[derive(Copy, Clone, PartialEq)]
pub enum Connect4Stone {
    None,
    Black,
    White,
}

impl Connect4Stone {
    fn next_stone(&self) -> Connect4Stone {
        match self {
            Connect4Stone::None => Connect4Stone::Black,
            Connect4Stone::Black => Connect4Stone::White,
            Connect4Stone::White => Connect4Stone::Black,
        }
    }
}

#[derive(Clone)]
pub struct Connect4Board {
    board: [[Connect4Stone; 6]; 7],
    column_height: [usize; 7],
    last_stone: Connect4Stone,
    winner: Option<Connect4Stone>,
}

impl Connect4Board {
    pub fn new() -> Connect4Board {
        Connect4Board {
            board: [[Connect4Stone::None; 6]; 7],
            column_height: [0; 7],
            last_stone: Connect4Stone::None,
            winner: None,
        }
    }

    pub fn get_board(&self) -> &[[Connect4Stone; 6]; 7] {
        &self.board
    }

    pub fn get_winner(&self) -> &Option<Connect4Stone> {
        &self.winner
    }

    pub fn get_column_height(&self, row_index: usize) -> usize {
        self.column_height[row_index]
    }

    pub fn checked_place_stone(&mut self, input: &FeatureInput) -> bool {
        if let (true, column_no) = self.validate_input(input) {
            self.unchecked_place_stone(column_no);
            true
        } else {
            false
        }
    }

    fn validate_input(&mut self, input: &FeatureInput) -> (bool, usize) {
        if let Some(str_value) = input.get_str_value().as_ref()
            && let Ok(number) = str_value.parse::<usize>()
            && number < 8
            && number > 0
            && self.column_height[number - 1] < 6
        {
            (true, number - 1)
        } else {
            (false, 0)
        }
    }

    fn get_next_stone(&mut self) -> Connect4Stone {
        let stone = self.last_stone.next_stone();
        self.last_stone = self.last_stone.next_stone();
        stone
    }

    fn unchecked_place_stone(&mut self, column_no: usize) {
        let height = self.column_height[column_no];
        self.board[column_no][height] = self.get_next_stone();
        self.column_height[column_no] += 1;
        if self.check_has_winner(column_no, height, &self.last_stone) {
            self.winner = Some(self.last_stone);
        }
    }

    fn check_has_winner(&self, x: usize, y: usize, value: &Connect4Stone) -> bool {
        let x = x as i32;
        let y = y as i32;
        let patterns = [
            // ＼
            (-1, -1),
            // ─
            (-1, 0),
            // ／
            (-1, 1),
            // │
            (0, 1),
        ];
        patterns.iter().any(|(x_add, y_add)| {
            let mut matched_len = 0;
            for i in 1..4 {
                let test_x = x + x_add * i;
                let test_y = y + y_add * i;
                let test_result = self.get_stone_include_outside(test_x, test_y) == value;
                if test_result {
                    matched_len += 1;
                } else {
                    break;
                }
            }
            if matched_len == 3 {
                return true;
            }
            for i in 1..(4 - matched_len) {
                let test_x = x + -x_add * i;
                let test_y = y + -y_add * i;
                let test_result = self.get_stone_include_outside(test_x, test_y) == value;
                if !test_result {
                    return false;
                }
            }
            true
        })
    }

    fn get_stone_include_outside(&self, x: i32, y: i32) -> &Connect4Stone {
        if x < 0 || y < 0 || 6 < x || 5 < y {
            return &Connect4Stone::None;
        }
        let x = x as usize;
        let y = y as usize;
        &self.board[x][y]
    }
}
