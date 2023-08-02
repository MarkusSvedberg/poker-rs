mod card;
mod deck;
use crate::deck::{Deck, Hand};

fn main() {
    let mut deck = Deck::new();
    deck.shuffle();

    println!("Deck: \n{deck}");
    println!("------------------------------");

    let hand: Hand = deck.deal_hand().unwrap();
    println!("Hand: {}", hand);
}
