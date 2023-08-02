mod card;
mod pokerhand;
use crate::pokerhand::Hand;

mod deck;
use crate::deck::Deck;

mod table;
use crate::table::Table;

fn main() {
    let mut deck = Deck::new();
    deck.shuffle();

    println!("Deck: \n{deck}");
    println!("------------------------------");

    let hand: Hand = deck.deal_hand().expect("Couldn't deal hand");
    println!("Hand: {}", hand);

    let mut table = Table::new();
    println!("Table before dealing: {}", table);
    table.deal_flop(&mut deck).expect("Couldn't deal flop");
    println!("Table after dealing flop: {}", table);

    table.deal_turn(&mut deck).expect("Couldn't deal turn");
    println!("Table after dealing turn: {}", table);

    table.deal_river(&mut deck).expect("Couldn't deal river");
    println!("Table after dealing river: {}", table);
}
