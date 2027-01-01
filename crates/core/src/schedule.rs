//! Spaced repetition, based on SM-2.

use serde::{Deserialize, Serialize};

const MINUTE: i64 = 60;
pub const DAY: i64 = 24 * 60 * MINUTE;
const MIN_EASE: f64 = 1.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Grade {
    Again,
    Hard,
    Good,
    Easy,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Card {
    pub ease: f64,
    /// Zero while the word is still in its first steps.
    pub interval_days: i64,
    /// Unix seconds.
    pub due_at: i64,
}

impl Card {
    /// A word just met: first review in ten minutes.
    pub fn learning(now: i64) -> Self {
        Self {
            ease: 2.5,
            interval_days: 0,
            due_at: now + 10 * MINUTE,
        }
    }

    /// A word the learner already knew: checked again in a month.
    pub fn already_known(now: i64) -> Self {
        Self {
            ease: 2.5,
            interval_days: 30,
            due_at: now + 30 * DAY,
        }
    }

    pub fn review(self, grade: Grade, now: i64) -> Self {
        let ease_change = match grade {
            Grade::Again => -0.2,
            Grade::Hard => -0.15,
            Grade::Good => 0.0,
            Grade::Easy => 0.15,
        };
        let ease = (self.ease + ease_change).max(MIN_EASE);
        let interval_days = match (grade, self.interval_days) {
            (Grade::Again, _) => 0,
            (Grade::Hard | Grade::Good, 0) => 1,
            (Grade::Easy, 0) => 4,
            (_, days) => {
                let grow = |factor: f64| (days as f64 * factor).round() as i64;
                // Each grade waits at least a day longer than the one below it.
                let hard = grow(1.2).max(days + 1);
                let good = grow(ease).max(hard + 1);
                let easy = grow(ease * 1.3).max(good + 1);
                match grade {
                    Grade::Hard => hard,
                    Grade::Good => good,
                    _ => easy,
                }
            }
        };
        let wait = if interval_days == 0 {
            10 * MINUTE
        } else {
            interval_days * DAY
        };
        Self {
            ease,
            interval_days,
            due_at: now + wait,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_answers_space_reviews_further_apart() {
        let mut card = Card::learning(0);
        let mut intervals = vec![];
        for _ in 0..4 {
            card = card.review(Grade::Good, card.due_at);
            intervals.push(card.interval_days);
        }
        assert_eq!(intervals, [1, 3, 8, 20]);
    }

    #[test]
    fn forgetting_brings_a_word_back_in_ten_minutes() {
        let card = Card::already_known(0).review(Grade::Again, 1_000);
        assert_eq!((card.interval_days, card.due_at), (0, 1_600));
    }

    #[test]
    fn better_grades_never_wait_less() {
        for interval_days in [0, 1, 3, 8, 30, 200] {
            for ease in [MIN_EASE, 2.5] {
                let card = Card {
                    ease,
                    interval_days,
                    due_at: 0,
                };
                let due = [Grade::Again, Grade::Hard, Grade::Good, Grade::Easy]
                    .map(|g| card.review(g, 0).due_at);
                assert!(due.is_sorted(), "{card:?} gave {due:?}");
            }
        }
    }

    #[test]
    fn ease_has_a_floor() {
        let mut card = Card::learning(0);
        for _ in 0..20 {
            card = card.review(Grade::Again, 0);
        }
        assert_eq!(card.ease, MIN_EASE);
    }
}
