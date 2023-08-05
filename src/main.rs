mod card;
mod pokerhand;
use crate::pokerhand::{Hand, PokerHand};

mod deck;
use crate::deck::Deck;

mod table;
use crate::table::Table;

fn main() {
    let mut best: Option<PokerHand> = None;

    for _ in 0..5000 {
        let mut deck = Deck::new();
        deck.shuffle();
        
        let hand: Hand = deck.deal_hand().expect("Couldn't deal hand");
        let mut table = Table::new();
        
        table.deal_flop(&mut deck).expect("Couldn't deal flop");
        table.deal_turn(&mut deck).expect("Couldn't deal turn");
        table.deal_river(&mut deck).expect("Couldn't deal river");
        
        let result = PokerHand::new(&hand, &table);

        if let Some(current) = &best {
            if current.handtype.partial_cmp(&result.handtype).expect("NaN??").is_lt() {
                best = Some(result);
            }
        } else {
            best = Some(result);
        }
    }

    println!("Best hand found: {}", best.expect("No hand found?!"));
}
