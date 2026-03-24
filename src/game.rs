use crate::{board::Board, position::Position};
use dialoguer::Input;

#[derive(Debug)]
pub enum Action {
    Flag,
    Question,
    Check,
}

#[derive(Debug)]
pub enum GameStatus {
    Win,
    Loose,
    Progress,
}

pub struct Game {
    board: Board,
}

impl Game {
    pub fn new() -> Self {
        Game {
            board: Board::new(10),
        }
    }

    pub fn end(&self, status: GameStatus) {
        println!("");

        match status {
            GameStatus::Loose => println!("Sorry ! You loose ❌"),
            GameStatus::Win => println!("GG ! You win 🎉"),
            _ => println!("Strange situation, game is not end..."),
        }
    }

    pub fn print(&self) {
        println!("");
        println!("Game as start 🎮");
        println!("");
        self.board.print();
        println!("");
        self.helpers();
    }

    pub fn clear(&self) {
        if cfg!(target_os = "windows") {
            std::process::Command::new("cmd")
                .args(["/c", "cls"])
                .status()
                .unwrap();
        } else {
            std::process::Command::new("clear").status().unwrap();
        }
    }

    pub fn ask_action(&mut self, first: bool) -> () {
        let action: String = Input::new()
            .with_prompt("Next action ?")
            .interact_text()
            .unwrap();

        match self.parse_action(action) {
            Err(s) => {
                println!("{}\n", s);
                self.ask_action(false);
            }
            Ok((action, position)) => {
                if first {
                    self.board.generate_mine(10, position.clone());
                }
                match self.board.action(action, position) {
                    GameStatus::Progress => {
                        self.clear();
                        self.print();
                        self.ask_action(false);
                    }
                    status => self.end(status),
                }
            }
        }
    }

    fn parse_action(&self, action_str: String) -> Result<(Action, Position), &str> {
        let mut action_str = action_str.to_lowercase();
        if action_str.len() < 2 || action_str.len() > 3 {
            return Err("Action invalid !");
        }

        let mut str_pos = action_str.clone();
        let mut action: Action = Action::Check;

        if action_str.len() == 3 {
            str_pos = action_str[1..].to_string();
            action_str = action_str[0..1].to_string();

            if action_str == String::from("q") {
                action = Action::Question
            } else if action_str == String::from("f") {
                action = Action::Flag
            } else {
                return Err("Action invalid !");
            }
        }
        let position = self.board.str_to_pos(str_pos);
        if let Err(_) = position {
            return Err("Action invalid !");
        }

        Ok((action, position.unwrap()))
    }

    fn helpers(&self) {
        println!("Flag mine = f[xy] (ex: fa7)");
        println!("Question mark mine = q[xy] (ex: qh4)");
        println!("Check position = [xy] (ex: b2)\n");
    }
}
