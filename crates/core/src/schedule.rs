//! Spaced repetition with FSRS-7: each word returns when the learner is about 90% likely to still know it.

use std::sync::LazyLock;

use fsrs::{FSRS, MemoryState};
use serde::{Deserialize, Serialize};

use crate::Result;

const MINUTE: i64 = 60;
pub const DAY: i64 = 24 * 60 * MINUTE;
const RETENTION: f32 = 0.9;
/// How often a new word is recalled before its first wait of a day or more.
const FIRST_RECALLS: u8 = 3;
/// The first long wait. FSRS alone gives about two months to a new word graded easy.
const LONGEST_FIRST_WAIT: i64 = 14;
/// A word that can wait this long counts as known.
const KNOWN_AFTER: i64 = 21 * DAY;

static MODEL: LazyLock<FSRS> = LazyLock::new(FSRS::default);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Grade {
    Again,
    Hard,
    Good,
    Easy,
}

pub const GRADES: [Grade; 4] = [Grade::Again, Grade::Hard, Grade::Good, Grade::Easy];

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Card {
    /// What FSRS knows about the word. None before its first answer.
    pub memory: Option<MemoryState>,
    /// Correct answers needed before the next wait of a day or more.
    pub recalls_left: u8,
    /// Unix seconds.
    pub due_at: i64,
    pub reviewed_at: Option<i64>,
}

impl Card {
    /// A word just met: first review in ten minutes.
    pub fn learning(now: i64) -> Self {
        Self {
            memory: None,
            recalls_left: FIRST_RECALLS,
            due_at: now + 10 * MINUTE,
            reviewed_at: None,
        }
    }

    /// A word the learner already knew: checked again in a month.
    pub fn already_known(now: i64) -> Self {
        Self {
            memory: Some(MemoryState {
                stability: 30.0,
                stability_fast: 30.0,
                difficulty: 5.0,
            }),
            recalls_left: 0,
            due_at: now + 30 * DAY,
            reviewed_at: Some(now),
        }
    }

    pub fn is_known(&self) -> bool {
        self.recalls_left == 0
            && self
                .reviewed_at
                .is_some_and(|at| self.due_at - at >= KNOWN_AFTER)
    }

    pub fn review(self, grade: Grade, now: i64) -> Result<Self> {
        let elapsed = self.reviewed_at.map_or(0, |at| (now - at).max(0));
        let states = MODEL.next_states_with_elapsed_days(
            self.memory,
            RETENTION,
            elapsed as f32 / DAY as f32,
        )?;
        let (state, recalls_left) = match grade {
            Grade::Again => (states.again, self.recalls_left.max(1)),
            Grade::Hard => (states.hard, self.recalls_left.saturating_sub(1)),
            Grade::Good => (states.good, self.recalls_left.saturating_sub(1)),
            Grade::Easy => (states.easy, 0),
        };
        let longest = if self.recalls_left > 0 {
            LONGEST_FIRST_WAIT
        } else {
            i64::MAX / DAY / 2
        };
        let wait = if recalls_left > 0 {
            10 * MINUTE
        } else {
            (state.interval.round() as i64).clamp(1, longest) * DAY
        };
        Ok(Self {
            memory: Some(state.memory),
            recalls_left,
            due_at: now + wait,
            reviewed_at: Some(now),
        })
    }

    /// The seconds to wait after each grade, in the order of `GRADES`.
    pub fn waits(self, now: i64) -> Result<Vec<i64>> {
        GRADES
            .iter()
            .map(|g| Ok(self.review(*g, now)?.due_at - now))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(mut card: Card, grades: &[Grade]) -> (Card, Vec<i64>) {
        let mut waits = vec![];
        for g in grades {
            let now = card.due_at;
            card = card.review(*g, now).unwrap();
            waits.push((card.due_at - now) / DAY);
        }
        (card, waits)
    }

    #[test]
    fn a_new_word_is_recalled_three_times_and_then_waits_longer_each_time() {
        let (card, waits) = after(Card::learning(0), &[Grade::Good; 7]);
        assert_eq!(waits[..2], [0, 0]);
        assert!(waits[2] >= 1 && waits[2] <= LONGEST_FIRST_WAIT, "{waits:?}");
        assert!(waits[2..].is_sorted_by(|a, b| a < b), "{waits:?}");
        assert!(card.is_known());
    }

    #[test]
    fn an_easy_new_word_waits_days_but_is_not_known_yet() {
        let (card, waits) = after(Card::learning(0), &[Grade::Easy]);
        assert!(waits[0] > 1 && waits[0] <= LONGEST_FIRST_WAIT, "{waits:?}");
        assert!(!card.is_known());
    }

    #[test]
    fn a_forgotten_word_returns_in_ten_minutes_and_needs_one_recall() {
        let known = Card::already_known(0);
        assert!(known.is_known());
        let (card, waits) = after(known, &[Grade::Again]);
        assert_eq!((waits[0], card.recalls_left), (0, 1));
        assert_eq!(card.due_at - card.reviewed_at.unwrap(), 10 * MINUTE);
        assert!(!card.is_known());
        let (card, waits) = after(card, &[Grade::Good]);
        assert!(card.recalls_left == 0 && waits[0] <= LONGEST_FIRST_WAIT);
    }

    #[test]
    fn better_grades_never_wait_less() {
        let histories: [&[Grade]; 5] = [
            &[],
            &[Grade::Again; 20],
            &[Grade::Hard; 6],
            &[Grade::Good; 8],
            &[Grade::Easy; 5],
        ];
        for history in histories {
            let (card, _) = after(Card::learning(0), history);
            for late in [0, 1, 40] {
                let waits = card.waits(card.due_at + late * DAY).unwrap();
                assert!(waits.is_sorted(), "{history:?} gave {waits:?}");
            }
        }
    }
}
