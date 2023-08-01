use std::fmt::Display;
use strum_macros::EnumIter;

#[derive(Copy, Clone, Debug, EnumIter)]
pub enum Suit{
    Hearts,
    Diamonds,
    Spades,
    Clubs,
}

impl From<&Suit> for String {
    fn from(value: &Suit) -> Self {
        match value {
            Suit::Hearts => String::from("h"),
            Suit::Diamonds => String::from("d"),
            Suit::Spades => String::from("s"),
            Suit::Clubs => String::from("c"),
        }
    }
}

impl Display for Suit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&Into::<String>::into(self))
    }
}

#[derive(Copy, Clone, Debug, EnumIter)]
pub enum Value{
    Ace,
    Two,
    Three,
    Four, 
    Five,
    Six, 
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King
}

impl From<&Value> for String {
    fn from(value: &Value) -> Self {
        match value {
            Value::Ace   => String::from("A"),
            Value::Two   => String::from("2"),
            Value::Three => String::from("3"),
            Value::Four  => String::from("4"),
            Value::Five  => String::from("5"),
            Value::Six   => String::from("6"),
            Value::Seven => String::from("7"),
            Value::Eight => String::from("8"),
            Value::Nine  => String::from("9"),
            Value::Ten   => String::from("T"),
            Value::Jack  => String::from("J"),
            Value::Queen => String::from("Q"),
            Value::King  => String::from("K"),
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&Into::<String>::into(self))
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Card {
    pub value: Value,
    pub suit: Suit,
}

impl Card {
    pub fn new(value: Value, suit: Suit) -> Card {
        Card { value, suit }
    }
}

impl From<&Card> for String {
    fn from(card: &Card) -> Self {
        Into::<String>::into(&card.value) + &Into::<String>::into(&card.suit) 
    }
}

impl Display for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&Into::<String>::into(self))
    }
}