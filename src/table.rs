use std::collections::HashMap;
use std::fmt::Display;

use strum::IntoEnumIterator;

use crate::card::Card;
use crate::player::Player;
use crate::deck::{Deck, NoCardsError};

#[derive(PartialEq, Eq, Hash, Debug, Clone, Copy, strum_macros::EnumIter)]
pub enum Seat {
    UTG,
    UTG2,
    UTG3,
    LJ,
    HJ,
    CO,
    BTN,
    SB,
    BB,
}

pub struct Table{
    pub players: HashMap<Seat, Player>,
    
    flop: Option<[Card; 3]>,
    turn:  Option<Card>,
    river: Option<Card>,

    trash: Vec<Card>,
}

impl Table{
    pub fn new() -> Table{
        Table { players: HashMap::new(), flop: None, turn: None, river: None, trash: vec![] }
    }

    pub fn get_cards(&self) -> Option<Vec<Card>>{
        if let Some(flop) = self.flop {
            let mut cards = Vec::new();

            for c in flop{
                cards.push(c);
            }

            if let Some(c) = self.turn{
                cards.push(c)
            }

            if let Some(c) = self.river{
                cards.push(c)
            }

            Some(cards)
        } else {
            None
        }   
    }

    pub fn deal_flop(&mut self, deck: &mut Deck) -> Result<(), NoCardsError>{
        let flop: Vec<Card> = self.deal_and_burn_n(deck, 3)?;
        self.flop = Some([flop[0], flop[1], flop[2]]);
        Ok(())
    }

    pub fn deal_turn(&mut self, deck: &mut Deck) -> Result<(), NoCardsError>{
        let turn: Vec<Card> = self.deal_and_burn_n(deck, 1)?;
        self.turn = Some(turn[0]);
        Ok(())
    }

    pub fn deal_river(&mut self, deck: &mut Deck) -> Result<(), NoCardsError>{
        let river: Vec<Card> = self.deal_and_burn_n(deck, 1)?;
        self.river = Some(river[0]);
        Ok(())
    }

    fn deal_and_burn_n(&mut self, deck: &mut Deck, n: u8) -> Result<Vec<Card>, NoCardsError> {
        let burn = deck.deal_n(n)?;
        let deal = deck.deal_n(n)?;

        self.trash.extend(burn);
        Ok(deal)   
    }
}

impl From<&Table> for String{
    fn from(table: &Table) -> Self {
        if let Some(cards) = table.get_cards(){
            let mut text = String::from("");
            for c in cards {
                text += &Into::<String>::into(&c);
            }
            text
        } else {
            String::from("No cards dealt")
        }
    }
}

impl Display for Table{
fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    f.write_str(&Into::<String>::into(self))
}
}