//! What a calendar has to say about its years, and the two conversions that follow from it.

/// Days are counted from 1970-01-01.
pub(super) trait CalendarAlgorithm {
    fn first_day(&self, year: i64) -> i64;

    /// Nothing for a month the year does not have.
    fn month_days(&self, year: i64, month: u8) -> u8;

    fn months(&self) -> u8 {
        12
    }

    /// The first and the last year it is known for.
    fn years(&self) -> (i64, i64);

    fn day_number(&self, (year, month, day): (i64, u8, u8)) -> Option<i64> {
        let (first, last) = self.years();
        if !(first..=last).contains(&year) || !(1..=self.months()).contains(&month) {
            return None;
        }
        if day == 0 || day > self.month_days(year, month) {
            return None;
        }
        let before = (1..month).map(|one| i64::from(self.month_days(year, one)));
        Some(self.first_day(year) + before.sum::<i64>() + i64::from(day) - 1)
    }

    fn date_on(&self, number: i64) -> Option<(i64, u8, u8)> {
        let (mut low, mut high) = self.years();
        if number < self.first_day(low) || number >= self.first_day(high + 1) {
            return None;
        }
        while low < high {
            let middle = low + (high - low + 1) / 2;
            if self.first_day(middle) <= number {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        let mut left = number - self.first_day(low);
        for month in 1..=self.months() {
            let days = self.month_days(low, month);
            if left < i64::from(days) {
                return Some((low, month, u8::try_from(left).ok()? + 1));
            }
            left -= i64::from(days);
        }
        None
    }
}
