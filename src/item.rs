use crate::position::Position;
pub enum Type {
    Mine,
    Empty,
}
pub enum Mark {
    Flag,
    Question,
    None,
}

pub struct Item {
    pub display: bool,
    pub item_type: Type,
    pub position: Position,
    pub neighboring_mine: i8,
    pub mark: Mark,
}

impl Item {
    pub fn new(position: Position) -> Self {
        Item {
            display: false,
            item_type: Type::Empty,
            position,
            neighboring_mine: 0,
            mark: Mark::None,
        }
    }
    pub fn print(&self) -> String {
        if !self.display {
            return match self.mark {
                Mark::Flag => String::from("F"),
                Mark::Question => String::from("?"),
                Mark::None => String::from("."),
            };
        }
        match self.item_type {
            Type::Empty => {
                let n = self.neighboring_mine;
                if n == 0 {
                    return String::from(" ");
                } else {
                    return n.to_string();
                }
            }
            Type::Mine => String::from("x"),
        }
    }
}
