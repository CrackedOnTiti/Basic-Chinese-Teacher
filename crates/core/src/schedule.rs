//! When a word comes back. Dates are the learner's local days.

use chrono::{Days, NaiveDate};

pub const MAX_LEVEL: u8 = 5;
/// From this level on a word counts as solid.
pub const SOLID: u8 = 3;
const KNOWN: u8 = 4;
/// Days until the next review, by level.
const GAPS: [u64; MAX_LEVEL as usize + 1] = [0, 1, 2, 3, 5, 7];
/// New words stop this many days before the exam, to leave time for reviews.
const REVIEW_ONLY_DAYS: i64 = 3;
/// No new characters to write on the last days before the exam.
const LAST_WRITING_DAYS: i64 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    pub level: u8,
    pub reviewed_on: NaiveDate,
    /// Last day the level went up. It goes up at most once a day.
    pub raised_on: Option<NaiveDate>,
    /// None for words marked as already known, which do not use up the daily new words.
    pub introduced_on: Option<NaiveDate>,
    /// Shown or answered wrong, and not answered right since.
    pub pending: bool,
}

impl Progress {
    pub fn introduced(today: NaiveDate) -> Self {
        Progress {
            level: 0,
            reviewed_on: today,
            raised_on: None,
            introduced_on: Some(today),
            pending: true,
        }
    }

    pub fn known(today: NaiveDate) -> Self {
        Progress {
            level: KNOWN,
            reviewed_on: today,
            raised_on: Some(today),
            introduced_on: None,
            pending: false,
        }
    }

    pub fn answer(&mut self, right: bool, today: NaiveDate) {
        self.reviewed_on = today;
        self.pending = !right;
        if !right {
            self.level = 0;
        } else if self.level < MAX_LEVEL && self.raised_on != Some(today) {
            self.level += 1;
            self.raised_on = Some(today);
        }
    }

    /// The next review, or None when nothing is left to do before the exam.
    ///
    /// Computed from the last answer each time, so changing the exam date moves every review.
    pub fn due(&self, exam: Option<NaiveDate>, today: NaiveDate) -> Option<NaiveDate> {
        if exam == Some(today) {
            return None;
        }
        if self.pending {
            return Some(self.reviewed_on);
        }
        // A word that failed after its rise of the day sits at level 0: it waits for tomorrow.
        let gap = GAPS[usize::from(self.level.min(MAX_LEVEL))].max(1);
        let due = self.reviewed_on + Days::new(gap);
        match exam {
            Some(exam) if today < exam => {
                let last = due.min(exam - Days::new(1));
                (last > self.reviewed_on).then_some(last)
            }
            _ => Some(due),
        }
    }

    pub fn is_due(&self, exam: Option<NaiveDate>, today: NaiveDate) -> bool {
        self.due(exam, today).is_some_and(|d| d <= today)
    }
}

/// How many more new words to show today.
pub fn new_words_left(
    unseen: usize,
    introduced_today: usize,
    exam: Option<NaiveDate>,
    per_day: usize,
    today: NaiveDate,
) -> usize {
    let quota = match exam {
        Some(exam) if exam == today => 0,
        Some(exam) if exam > today => {
            let days = ((exam - today).num_days() - REVIEW_ONLY_DAYS).max(1) as usize;
            (unseen + introduced_today).div_ceil(days)
        }
        _ => per_day,
    };
    quota.saturating_sub(introduced_today).min(unseen)
}

/// How many more new characters to write today. Unlike words, there are too many to finish, so
/// the number a day is fixed.
pub fn new_characters_left(
    unseen: usize,
    introduced_today: usize,
    exam: Option<NaiveDate>,
    per_day: usize,
    today: NaiveDate,
) -> usize {
    let near = exam.is_some_and(|e| (0..=LAST_WRITING_DAYS).contains(&(e - today).num_days()));
    let quota = if near { 0 } else { per_day };
    quota.saturating_sub(introduced_today).min(unseen)
}

/// How many characters will have been started by the exam.
pub fn characters_by_exam(
    unseen: usize,
    started: usize,
    left_today: usize,
    exam: NaiveDate,
    per_day: usize,
    today: NaiveDate,
) -> usize {
    let days = ((exam - today).num_days() - LAST_WRITING_DAYS - 1).max(0) as usize;
    started + (left_today + days * per_day).min(unseen)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2027, 1, d).unwrap()
    }

    fn at_level(level: u8, d: u32) -> Progress {
        Progress {
            level,
            reviewed_on: day(d),
            raised_on: None,
            introduced_on: None,
            pending: false,
        }
    }

    #[test]
    fn gaps_follow_the_level() {
        for (level, gap) in [(1, 1), (2, 2), (3, 3), (4, 5), (5, 7)] {
            assert_eq!(at_level(level, 1).due(None, day(1)), Some(day(1 + gap)));
        }
    }

    #[test]
    fn a_new_word_is_due_the_same_day() {
        assert!(Progress::introduced(day(1)).is_due(None, day(1)));
    }

    #[test]
    fn a_right_answer_moves_up_once_a_day() {
        let mut p = Progress::introduced(day(1));
        p.answer(true, day(1));
        p.answer(true, day(1));
        assert_eq!(p.level, 1);
        p.answer(true, day(2));
        assert_eq!(p.level, 2);
    }

    #[test]
    fn the_level_stops_at_the_top() {
        let mut p = at_level(MAX_LEVEL, 1);
        p.answer(true, day(8));
        assert_eq!(p.level, MAX_LEVEL);
        assert_eq!(p.due(None, day(8)), Some(day(15)));
    }

    #[test]
    fn a_wrong_answer_drops_to_zero_and_stays_due() {
        let mut p = at_level(4, 1);
        p.answer(false, day(6));
        assert_eq!(p.level, 0);
        assert!(p.is_due(None, day(6)));
    }

    #[test]
    fn failing_after_the_rise_of_the_day_waits_for_tomorrow() {
        let mut p = Progress::introduced(day(1));
        p.answer(true, day(1));
        p.answer(false, day(1));
        p.answer(true, day(1));
        assert_eq!(p.level, 0);
        assert_eq!(p.due(None, day(1)), Some(day(2)));
    }

    #[test]
    fn known_words_start_solid() {
        let p = Progress::known(day(1));
        assert_eq!(p.level, 4);
        assert!(p.level >= SOLID);
        assert_eq!(p.due(None, day(1)), Some(day(6)));
    }

    #[test]
    fn nothing_is_scheduled_after_the_day_before_the_exam() {
        let exam = Some(day(12));
        assert_eq!(at_level(5, 8).due(exam, day(8)), Some(day(11)));
        assert_eq!(at_level(1, 11).due(exam, day(11)), None);
        assert_eq!(at_level(1, 5).due(exam, day(12)), None);
        for level in 0..=MAX_LEVEL {
            for d in 1..12 {
                if let Some(due) = at_level(level, d).due(exam, day(d)) {
                    assert!(due < day(12) && due > day(d));
                }
            }
        }
    }

    #[test]
    fn reviews_come_back_after_the_exam() {
        assert!(at_level(1, 11).is_due(Some(day(12)), day(13)));
    }

    #[test]
    fn new_words_are_spread_until_three_days_before_the_exam() {
        let exam = Some(day(12));
        assert_eq!(new_words_left(264, 0, exam, 10, day(1)), 33);
        assert_eq!(new_words_left(254, 10, exam, 10, day(1)), 23);
        assert_eq!(new_words_left(231, 33, exam, 10, day(1)), 0);
        let mut unseen = 264;
        for d in 1..=8 {
            unseen -= new_words_left(unseen, 0, exam, 10, day(d));
        }
        assert_eq!(unseen, 0);
    }

    #[test]
    fn new_characters_stop_two_days_before_the_exam() {
        let exam = Some(day(12));
        assert_eq!(new_characters_left(295, 0, exam, 10, day(1)), 10);
        assert_eq!(new_characters_left(295, 4, exam, 10, day(9)), 6);
        assert_eq!(new_characters_left(295, 0, exam, 10, day(10)), 0);
        assert_eq!(new_characters_left(295, 0, exam, 10, day(12)), 0);
        assert_eq!(new_characters_left(295, 0, exam, 10, day(13)), 10);
        assert_eq!(new_characters_left(3, 0, None, 10, day(1)), 3);
    }

    #[test]
    fn ten_a_day_from_the_first_makes_ninety_characters() {
        assert_eq!(characters_by_exam(295, 0, 10, day(12), 10, day(1)), 90);
        assert_eq!(characters_by_exam(285, 10, 0, day(12), 10, day(1)), 90);
        assert_eq!(characters_by_exam(205, 90, 0, day(12), 10, day(10)), 90);
        assert_eq!(characters_by_exam(5, 290, 5, day(12), 10, day(1)), 295);
    }

    #[test]
    fn without_an_exam_the_daily_number_is_fixed() {
        assert_eq!(new_words_left(264, 4, None, 10, day(1)), 6);
        assert_eq!(new_words_left(3, 0, None, 10, day(1)), 3);
        assert_eq!(new_words_left(50, 0, Some(day(12)), 10, day(13)), 10);
        assert_eq!(new_words_left(50, 0, Some(day(12)), 10, day(12)), 0);
    }
}
