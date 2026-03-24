use crate::{
    game::{Action, GameStatus},
    item::{Item, Mark, Type},
    position::Position,
};
use rand::prelude::*;

pub struct Board {
    header: Vec<String>,
    lines: Vec<Vec<Item>>,
}

impl Board {
    pub fn new(size: i8) -> Self {
        let header: Vec<String> = (0..size)
            .map(|i| (b'a' + i as u8) as char)
            .map(|c| c.to_string())
            .collect();

        let mut lines = vec![];

        for y in 0..size {
            let mut line: Vec<Item> = Vec::with_capacity(size as usize);
            for x in 0..size {
                line.push(Item::new(Position::new(x, y)));
            }
            lines.push(line);
        }

        Board { header, lines }
    }

    pub fn print(&self) {
        println!("      {}", self.header.join(" "));
        self.print_sep();
        for (i, line) in self.lines.iter().enumerate() {
            println!(
                "{:^3} | {} | {:^3}",
                i,
                line.iter()
                    .map(|item| item.print())
                    .collect::<Vec<_>>()
                    .join(" "),
                i
            );
        }
        self.print_sep();
        println!("      {}", self.header.join(" "));
    }

    pub fn generate_mine(&mut self, nb: i8, exclude: Position) {
        let mut rng = rand::rng();
        let range: Vec<usize> = (0..self.lines[0].len()).collect();
        let mut vexclude = self.neighboring_cells(exclude.clone());
        vexclude.push(exclude);

        let mut count = 0;
        while count < nb {
            let x = range.choose(&mut rng).unwrap();
            let y = range.choose(&mut rng).unwrap();
            let item: &mut Item = &mut self.lines[*y][*x];
            let is_exclude = vexclude
                .iter()
                .find(|p| **p == Position::new(*x as i8, *y as i8));

            if let Some(_) = is_exclude {
                continue;
            }
            if let Type::Mine = item.item_type {
                continue;
            }
            item.item_type = Type::Mine;
            let position = item.position.clone();

            self.neighboring_cells(position)
                .iter_mut()
                .for_each(|position| {
                    let item: &mut Item = &mut self.lines[position.y as usize][position.x as usize];
                    item.neighboring_mine += 1;
                });
            count += 1;
        }
    }

    pub fn str_to_pos(&self, str_pos: String) -> Result<Position, ()> {
        let mut chars = str_pos.chars();
        let y = chars.next().unwrap();
        let x = chars.next().unwrap();

        let y = y as u32 - 'a' as u32;
        let x = x.to_string().parse::<u32>();
        if let Err(_) = x {
            return Err(());
        }
        let x = x.unwrap();

        let size = self.lines.len();
        if x >= size as u32 || y >= size as u32 {
            return Err(());
        }

        Ok(Position::new(x as i8, y as i8))
    }

    pub fn action(&mut self, action: Action, position: Position) -> GameStatus {
        let item: &mut Item = &mut self.lines[position.x as usize][position.y as usize];

        match action {
            Action::Flag => {
                item.mark = Mark::Flag;
                return GameStatus::Progress;
            }
            Action::Question => {
                item.mark = Mark::Question;
                return GameStatus::Progress;
            }
            Action::Check => {
                if let Type::Mine = item.item_type {
                    return GameStatus::Loose;
                }

                if item.display {
                    return GameStatus::Progress;
                }
                item.display = true;
                let position = item.position.clone();
                if item.neighboring_mine == 0 {
                    self.show_neighbors(position);
                }

                if self.is_complete() {
                    return GameStatus::Win;
                } else {
                    return GameStatus::Progress;
                }
            }
        }
    }

    fn is_complete(&self) -> bool {
        for lines in &self.lines {
            for item in lines {
                if let Type::Mine = item.item_type {
                    continue;
                }
                if item.display == false {
                    return false;
                }
            }
        }

        true
    }

    fn show_neighbors(&mut self, position: Position) {
        let neighbors = self.neighboring_cells(position);
        for neighbor in neighbors {
            let item: &mut Item = &mut self.lines[neighbor.y as usize][neighbor.x as usize];
            if item.display {
                continue;
            }
            item.display = true;
            if item.neighboring_mine == 0 {
                let position = item.position.clone();
                self.show_neighbors(position);
            }
        }
    }

    fn neighboring_cells(&mut self, position: Position) -> Vec<Position> {
        let mut neighbors = vec![];
        let size = self.lines.len() as i8;

        let directions: [(i8, i8); 8] = [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ];

        for (x, y) in directions {
            let (x, y) = (position.x + x, position.y + y);

            if 0 <= x && x < size && 0 <= y && y < size {
                neighbors.push(Position::new(x, y));
            }
        }

        neighbors
    }

    fn print_sep(&self) {
        println!(
            "{}",
            (0..self.header.len() * 2 + 11)
                .map(|_| String::from("-"))
                .collect::<Vec<String>>()
                .join("")
        );
    }
}
