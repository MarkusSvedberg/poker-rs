use std::fmt::{Display, Write};

use strum::IntoEnumIterator;

use rand::thread_rng;
use rand::seq::SliceRandom;

use crate::card::{Card, Rank, Suit};

#[derive(Debug)]
pub struct NoCardsError;

pub struct Deck{
    cards: Vec<Card>
}

impl Deck{
    pub fn new() -> Deck{
        let mut deck: Deck = Deck { cards: Vec::new() };

        for suit in Suit::iter(){
            for rank in Rank::iter(){
                deck.cards.push(Card::new(rank, suit));
            }
        }

        deck
    }

    pub fn shuffle(&mut self){
        self.cards.shuffle(&mut thread_rng());
    }

    pub fn deal_hand(&mut self) -> Result<Hand, NoCardsError> {
        let cards = self.deal_n(2)?;

        if cards[0] > cards[1] {
            Ok(Hand { first: cards[0], second: cards[1] })
        } else {
            Ok(Hand { first: cards[1], second: cards[0] })
        }
    }

    pub fn deal_n(&mut self, num: u8) -> Result<Vec<Card>, NoCardsError> {
        let mut cards = Vec::<Card>::new();
        for _ in 0..num {
            if let Some(card) = self.deal_one() {
                cards.push(card);
            } else {
                return Err(NoCardsError);
            }
        }

        Ok(cards)
    }

    fn deal_one(&mut self) -> Option<Card>{
        self.cards.pop()
    }

}

impl Display for Deck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for card in &self.cards {
            f.write_str(&Into::<String>::into(card))?;
            f.write_char(' ')?;
        }
        Ok(())
    }
}

pub struct Hand{
    first: Card,
    second: Card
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
