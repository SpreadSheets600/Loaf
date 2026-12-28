use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Focus,
    Break,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub subject: String,
    pub focus_ms: u64,
    pub break_ms: u64,
    pub rounds: u32,
    pub round: u32,
    pub phase: Phase,
    pub left_ms: u64,
    pub strays: u32,
}

#[derive(Debug, PartialEq)]
pub enum Step {
    Same,
    Break,
    Focus,
    Done,
}

impl Session {
    pub fn new(subject: String, focus_ms: u64, break_ms: u64, rounds: u32) -> Self {
        Self { subject, focus_ms, break_ms, rounds, round: 1, phase: Phase::Focus, left_ms: focus_ms, strays: 0 }
    }

    pub fn advance(&mut self, ms: u64) -> Step {
        self.left_ms = self.left_ms.saturating_sub(ms);
        if self.left_ms > 0 {
            return Step::Same;
        }
        if self.phase == Phase::Focus && self.round >= self.rounds {
            return Step::Done;
        }
        if self.phase == Phase::Focus && self.break_ms > 0 {
            self.phase = Phase::Break;
            self.left_ms = self.break_ms;
            return Step::Break;
        }
        self.phase = Phase::Focus;
        self.round += 1;
        self.left_ms = self.focus_ms;
        Step::Focus
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_have_breaks_between_them_and_none_at_the_end() {
        let mut session = Session::new("Maths".into(), 50, 10, 2);
        assert_eq!(session.advance(49), Step::Same);
        assert_eq!(session.advance(1), Step::Break);
        assert_eq!((session.round, session.left_ms), (1, 10));
        assert_eq!(session.advance(10), Step::Focus);
        assert_eq!((session.round, session.left_ms), (2, 50));
        assert_eq!(session.advance(500), Step::Done);
    }

    #[test]
    fn without_breaks_one_round_follows_the_other() {
        let mut session = Session::new(String::new(), 50, 0, 2);
        assert_eq!(session.advance(50), Step::Focus);
        assert_eq!(session.round, 2);
        assert_eq!(session.advance(50), Step::Done);
    }
}
