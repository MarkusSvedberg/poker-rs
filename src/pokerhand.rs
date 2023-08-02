use std::fmt::Display;

use crate::card::Card;
use crate::table::Table;

pub struct Hand{
    first: Card,
    second: Card
}

impl Hand {
    pub fn new(first: Card, second: Card) -> Hand{
        if first > second {
            Hand { first, second }
        } else {
            Hand { second, first }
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

#[derive(PartialEq, PartialOrd, strum_macros::Display)]
enum HandType{
    HighCard,
    Pair,
    TwoPair,
    Straight,
    Flush,
    FullHouse,
    ThreeOfAKind,
    FourOfAKind,
    StraightFlush,
    RoyalFlush,
}

pub struct PokerHand{
    handtype: HandType,
    hand: Vec<Card>
}

impl Display for PokerHand{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.handtype.to_string())?;
        f.write_str(": ")?;
        for c in &self.hand {
            f.write_str(&c.to_string())?;
        }
        Ok(())
    }
}

impl PokerHand{
    pub fn new(hand: &Hand, table: &Table) -> PokerHand{
        if let Some(mut allcards) = table.get_cards() {
            allcards.push(hand.first);
            allcards.push(hand.second);

            pokerhand_from_seven(&mut allcards)

        } else {
            unreachable!("No cards on the table?");
        }
    }
}

fn pokerhand_from_seven(cards: &mut Vec<Card>) -> PokerHand{
    cards.sort_unstable();
    cards.reverse();

    if let Some(ph) = check_four_of_a_kind(&cards){
        return ph;
    }

    if let Some(ph) = check_three_of_a_kind(&cards){
        return ph;
    }

    if let Some(ph) = check_two_pair(&cards){
        return ph;
    }

    if let Some(ph) = check_pair(&cards) {
        return ph;
    }
 
    PokerHand { handtype: HandType::HighCard, hand: cards[0..5].to_vec() }
}

fn check_pair(cards: &Vec<Card>) -> Option<PokerHand> {
    for c1 in cards {
        for c2 in cards {
            if c1 != c2 && c1.rank == c2.rank {
                let mut hand_cards = vec![*c1, *c2];
                fill_hand(&mut hand_cards, cards.clone());
                
                return Some(PokerHand { handtype: HandType::Pair, hand: hand_cards })
            }
        }
    }
    None
}

fn check_two_pair(cards: &Vec<Card>) -> Option<PokerHand>{
    let mut first_pair: Option<[Card; 2]> = None;

    for c1 in cards {
        for c2 in cards {
            if c1 != c2 && c1.rank == c2.rank {

                if let Some(pair) = first_pair {
                    if pair[0].rank != c1.rank {
                        let mut hand_cards = vec![pair[0], pair[1], *c1, *c2];
                        fill_hand(&mut hand_cards, cards.clone());

                        return Some(PokerHand { handtype: HandType::TwoPair, hand: hand_cards });
                    }
                } else {
                    first_pair = Some([*c1, *c2]);
                }

            }
        }
    }
    None
}

fn check_three_of_a_kind(cards: &Vec<Card>) -> Option<PokerHand>{
    for c1 in cards{
        for c2 in cards {
            for c3 in cards {
                if (c1 != c2 && c1 != c3 && c2 != c3) 
                && (c1.rank == c2.rank && c1.rank == c3.rank) {
                    let mut hand_cards = vec![*c1, *c2, *c3];
                    fill_hand(&mut hand_cards, cards.clone());
                    return Some(PokerHand{ handtype: HandType::ThreeOfAKind, hand: hand_cards })
                }
            }
        }
    }
    None
}

fn check_four_of_a_kind(cards: &Vec<Card>) -> Option<PokerHand>{
    for c1 in cards{
        for c2 in cards {
            for c3 in cards {
                for c4 in cards{
                    if (c1 != c2 && c1 != c3 && c1 != c4 && c2 != c3 && c2 != c4 && c3 != c4) 
                    && (c1.rank == c2.rank && c1.rank == c3.rank && c1.rank == c4.rank) {
                        let mut hand_cards = vec![*c1, *c2, *c3, *c4];
                        fill_hand(&mut hand_cards, cards.clone());
                        return Some(PokerHand{ handtype: HandType::FourOfAKind, hand: hand_cards })
                    }
                }
            }
        }
    }
    None
}

fn fill_hand(predecided: &mut Vec<Card>, cards: Vec<Card>){
    let mut idx = 0;
    while predecided.len() < 5 {
        if !predecided.contains(&cards[idx]) {
            predecided.push(cards[idx]);
        }
        idx += 1;
    }
}