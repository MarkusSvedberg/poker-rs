mod card;
use std::fmt::{Display, Write};

use crate::card::{Card, Value, Suit};
use strum::IntoEnumIterator;

use rand::thread_rng;
use rand::seq::SliceRandom;

struct Deck{
    cards: Vec<Card>
}

impl Deck{
    fn new() -> Deck{
        let mut deck: Deck = Deck { cards: Vec::new() };

        for suit in Suit::iter(){
            for value in Value::iter(){
                deck.cards.push(Card::new(value, suit));
            }
        }

        deck
    }

    fn shuffle(&mut self){
        self.cards.shuffle(&mut thread_rng());
    }

    fn draw(&mut self) -> Option<Card>{
        self.cards.pop()
    }

    fn deal(&mut self, num: u8) -> Result<Vec<Card>, NoCardsError> {
        let mut cards = Vec::<Card>::new();
        for _ in 0..num {
            if let Some(card) = self.draw() {
                cards.push(card);
            } else {
                return Err(NoCardsError);
            }
        }

        Ok(cards)
    }
}

#[derive(Debug)]
struct NoCardsError;

impl Display for Deck {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for card in &self.cards {
            f.write_str(&Into::<String>::into(card))?;
            f.write_char(' ')?;
        }
        Ok(())
    }
}


fn main() {
    let mut deck = Deck::new();

    println!("Deck: \n{deck}");
    deck.shuffle();
    println!("------------------------------");

    let hand = deck.deal(2).unwrap();
    println!("Hand: {:#?}", hand);
}
