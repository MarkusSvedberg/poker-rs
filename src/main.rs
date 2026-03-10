use std::collections::HashMap;
use strum::IntoEnumIterator;

mod card;
mod pokerhand;
use crate::pokerhand::{Hand, PokerHand, HandType};

mod deck;
use crate::deck::Deck;

mod table;
use crate::table::{Seat, Table};

mod player;
use crate::player::Player;

fn add_player(table: &mut Table, player: Player) -> Option<Seat> {
    for seat in Seat::iter() {
        if table.players.get(&seat) == None {
            table.players.insert(seat, player);
            return Some(seat);
        }
    }

    None
}

fn main() {
    let mut table = Table::new();

    for i in 0..9 {
        let Seat = add_player(&mut table, Player{ name: String::from("Player ") + &i.to_string(), chips: 500, hand: None }).unwrap();
    }

    return;
    let mut hands_count: HashMap<HandType, usize> = HashMap::new();

    for handtype in HandType::iter() {
        hands_count.insert(handtype, 0);
    }

    

    for _ in 0..5000 {
        let mut deck = Deck::new();
        deck.shuffle();
        
        let hand: Hand = deck.deal_hand().expect("Couldn't deal hand");
        let mut table = Table::new();
        
        table.deal_flop(&mut deck).expect("Couldn't deal flop");
        table.deal_turn(&mut deck).expect("Couldn't deal turn");
        table.deal_river(&mut deck).expect("Couldn't deal river");
        
        let result = PokerHand::new(&hand, &table);

        *hands_count.get_mut(&result.handtype).expect("New hand type?!") += 1;
    }

    println!("Number of hands found: {:#?}", hands_count);
}
