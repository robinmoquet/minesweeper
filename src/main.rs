use dialoguer::Confirm;
use minesweeper::Game;

fn main() {
    let mut game = Game::new();
    let start_game = Confirm::new()
        .with_prompt("The game is about to start, are you ready ?")
        .interact()
        .unwrap();

    if start_game {
        game.clear();
        game.print();

        game.ask_action(true);
    } else {
        println!("See you later 👋")
    }
}
