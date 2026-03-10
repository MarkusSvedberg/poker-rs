use crate::pokerhand::Hand;

pub struct Action {
    actiontype: ActionType,
    size: usize,
}

enum ActionType {
    Fold,
    Check,
    Call,
    Bet,
    Raise,
    Allin,
}

#[derive(PartialEq, Eq, Debug)]
pub struct Player {
    name: String,
    chips: usize,
    hand: Option<Hand>, 
}

impl Player {
    pub fn takeaction(&self) -> Action {
        self.check()
    }

    fn fold(&self) -> Action {
        Action { actiontype: ActionType::Fold, size: 0 }
    }

    fn check(&self) -> Action {
        Action { actiontype: ActionType::Check, size: 0 }
    }

    fn allin(&self) -> Action {
        Action { actiontype: ActionType::Check, size: self.chips }
    }
}