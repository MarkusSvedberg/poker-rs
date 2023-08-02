mod card;
mod pokerhand;
use crate::pokerhand::{Hand, PokerHand};

mod deck;
use crate::deck::Deck;

mod table;
use crate::table::Table;

fn main() {
    let mut deck = Deck::new();
    deck.shuffle();

    let hand: Hand = deck.deal_hand().expect("Couldn't deal hand");
    println!("Hand: {}", hand);
    println!("------------------------------");

    let mut table = Table::new();
    println!("Table before dealing: {}", table);
    table.deal_flop(&mut deck).expect("Couldn't deal flop");
    println!("Table after dealing flop: {}", table);

    table.deal_turn(&mut deck).expect("Couldn't deal turn");
    println!("Table after dealing turn: {}", table);

    table.deal_river(&mut deck).expect("Couldn't deal river");
    println!("Table after dealing river: {}", table);

    println!("------------------------------");
    println!("Achieved hand: {}", PokerHand::new(&hand, &table))
}
