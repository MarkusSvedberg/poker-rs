use std::fmt::Display;

use crate::card::{Card, Suit, Rank};
use crate::table::Table;


#[derive(PartialEq, Eq, Debug)]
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

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Hash, strum_macros::EnumIter, strum_macros::Display)]
pub enum HandType{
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
    pub handtype: HandType,
    pub hand: Vec<Card>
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

            /* let mut cards = vec![Card::new(Rank::Seven, Suit::Spades),
                                            Card::new(Rank::Six, Suit::Spades),
                                            Card::new(Rank::Ace, Suit::Hearts),
                                            Card::new(Rank::Three, Suit::Hearts), 
                                            Card::new(Rank::Five, Suit::Hearts),
                                            Card::new(Rank::Four, Suit::Hearts),
                                            Card::new(Rank::Two, Suit::Hearts)];
            pokerhand_from_seven(&mut cards) */

            pokerhand_from_seven(&mut allcards)

        } else {
            unreachable!("No cards on the table?");
        }
    }
}

static CHECK_FNS: [fn(&Vec<Card>) -> Option<PokerHand>; 9] = [
    check_royal_flush,
    check_straight_flush,
    check_four_of_a_kind, 
    check_full_house,
    check_flush,
    check_straight, 
    check_three_of_a_kind, 
    check_two_pair,
    check_pair
    ];

fn pokerhand_from_seven(cards: &mut Vec<Card>) -> PokerHand{
    cards.sort_unstable();
    cards.reverse();

    for f in CHECK_FNS {
        if let Some(ph) = f(&cards) {
            return ph;
        }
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
    let mut first_pair: Option<(Card, Card)> = None;

    for c1 in cards {
        for c2 in cards {
            if c1 != c2 && c1.rank == c2.rank {

                if let Some(pair) = first_pair {
                    if pair.0.rank != c1.rank {
                        let mut hand_cards = vec![pair.0, pair.1, *c1, *c2];
                        fill_hand(&mut hand_cards, cards.clone());

                        return Some(PokerHand { handtype: HandType::TwoPair, hand: hand_cards });
                    }
                } else {
                    first_pair = Some((*c1, *c2));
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

fn check_straight(cards: &Vec<Card>) -> Option<PokerHand> {
    let mut hand_cards= vec![];

    for i in 0..cards.len()-1 {
        let c1 = cards[i];
        let c2 = cards[i+1];

        if hand_cards.is_empty() {
            hand_cards.push(c1);
        }

        
        if c1 != c2 && (Into::<u8>::into(c2.rank) + 1u8) == c1.rank.into() {
            hand_cards.push(c2);

        } else {
            hand_cards = vec![];
        }

        if hand_cards.len() == 5 {
            return Some(PokerHand { handtype: HandType::Straight, hand: hand_cards });
        } else if hand_cards.len() == 4 && c2.rank == Rank::Two && cards[0].rank == Rank::Ace {
            hand_cards.push(cards[0]);
            return Some(PokerHand { handtype: HandType::Straight, hand: hand_cards });
        }
    }
    None
}

fn check_flush(cards: &Vec<Card>) -> Option<PokerHand> {
    let mut hand_cards: Vec<Card>= vec![];
    let mut suit_count: [i32; 4] = [0, 0, 0, 0];
    for c in cards{
        match c.suit {
            Suit::Hearts    => suit_count[0] += 1,
            Suit::Spades    => suit_count[1] += 1,
            Suit::Diamonds  => suit_count[2] += 1,
            Suit::Clubs     => suit_count[3] += 1,
        }
    }

    let suit = match suit_count {
        [5..=7, _, _, _] => Suit::Hearts,
        [_, 5..=7, _, _] => Suit::Spades,
        [_, _, 5..=7, _] => Suit::Diamonds,
        [_, _, _, 5..=7] => Suit::Clubs,
        _ => return None
    };

    for c in cards {
        if c.suit == suit {
            hand_cards.push(*c);
        }
        if hand_cards.len() == 5 {
            break; 
        }
    }

    Some(PokerHand { handtype: HandType::Flush, hand: hand_cards })
    
}

fn check_full_house(cards: &Vec<Card>) -> Option<PokerHand>{
    if let Some(trips) = check_three_of_a_kind(cards) {
        let rank1 = trips.hand[0].rank;
        for c1 in cards {
            for c2 in cards {
                if c1 != c2 && c1.rank == c2.rank && c1.rank != rank1 {
                    return Some(PokerHand { handtype: HandType::FullHouse, 
                        hand: vec![trips.hand[0], trips.hand[1], trips.hand[2], *c1, *c2] })
                }
            }
        }
    }

    None
}

fn check_straight_flush(cards: &Vec<Card>) -> Option<PokerHand> {    
    if let Some(hand2) = check_flush(&cards) {
        let flush_suit = hand2.hand[0].suit;
        let suited_cards = cards.to_owned().into_iter().filter(|c| c.suit == flush_suit).collect();
        if let Some(hand1) = check_straight(&suited_cards) {
            return Some(PokerHand { handtype: HandType::StraightFlush, hand: hand1.hand});
        }
    }
    
    None
}

fn check_royal_flush(cards: &Vec<Card>) -> Option<PokerHand> {
    if let Some(hand) = check_straight_flush(cards) {
        if hand.hand[0].rank == Rank::Ace {
            return Some( PokerHand { handtype: HandType::RoyalFlush, hand: hand.hand });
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