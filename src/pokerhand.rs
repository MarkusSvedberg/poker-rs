use std::fmt::Display;

use crate::card::Card;

pub struct Hand{
    first: Card,
    second: Card
}

impl Hand {
    pub fn new(first: Card, second: Card) -> Hand{
        if first > second {
            Hand { first: first, second: second }
        } else {
            Hand { first: first, second: second }
        }
    }
}

impl From<&Hand> for String{
    fn from(hand: &Hand) -> Self {
        Into::<String>::into(&hand.first) + &Into::<String>::into(&hand.second)
    }
}

impl Display for Hand{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&Into::<String>::into(self))
    }
}