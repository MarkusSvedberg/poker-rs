use std::fmt::Display;
use strum_macros::EnumIter;

#[derive(Copy, Clone, Debug, EnumIter, PartialEq, Eq)]
pub enum Suit{
    Hearts,
    Diamonds,
    Spades,
    Clubs,
}

impl From<&Suit> for String {
    fn from(rank: &Suit) -> Self {
        match rank {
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

#[derive(Copy, Clone, Debug, EnumIter, PartialEq, Eq)]
pub enum Rank{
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

impl From<&Rank> for String {
    fn from(rank: &Rank) -> Self {
        match rank {
            Rank::Ace   => String::from("A"),
            Rank::Two   => String::from("2"),
            Rank::Three => String::from("3"),
            Rank::Four  => String::from("4"),
            Rank::Five  => String::from("5"),
            Rank::Six   => String::from("6"),
            Rank::Seven => String::from("7"),
            Rank::Eight => String::from("8"),
            Rank::Nine  => String::from("9"),
            Rank::Ten   => String::from("T"),
            Rank::Jack  => String::from("J"),
            Rank::Queen => String::from("Q"),
            Rank::King  => String::from("K"),
        }
    }
}

impl From<Rank> for u8 {
    fn from(rank: Rank) -> Self {
        match rank {
            Rank::Ace   => 14,
            Rank::Two   => 2,
            Rank::Three => 3,
            Rank::Four  => 4,
            Rank::Five  => 5,
            Rank::Six   => 6,
            Rank::Seven => 7,
            Rank::Eight => 8,
            Rank::Nine  => 9,
            Rank::Ten   => 10,
            Rank::Jack  => 11,
            Rank::Queen => 12,
            Rank::King  => 13,
        }
    }
}

impl Display for Rank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&Into::<String>::into(self))
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

impl Card {
    pub fn new(rank: Rank, suit: Suit) -> Card {
        Card { rank, suit }
    }
}

impl From<&Card> for String {
    fn from(card: &Card) -> Self {
        Into::<String>::into(&card.rank) + &Into::<String>::into(&card.suit) 
    }
}

impl PartialEq for Card {
    fn eq(&self, other: &Self) -> bool {
        self.rank == other.rank && self.suit == other.suit
    }
}

impl PartialOrd for Card {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let v1: u8 = self.rank.into();
        let v2: u8 = other.rank.into();
        v1.partial_cmp(&v2)
    }
}

impl Ord for Card {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.partial_cmp(other).expect("Uncomparable value of cards??")
    }
}

impl Eq for Card {}

impl Display for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&Into::<String>::into(self))
    }
}