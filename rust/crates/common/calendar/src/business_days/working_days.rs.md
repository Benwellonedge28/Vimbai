# business_days/working_days.rs

## As built, 2026-12-27

What every calendar of working days can do: the next one, the one before, so many later, and how many there are. A search that finds none within a year is an error. The design asks for this in several files; here it is one trait, so that several calendars together can do it too.

| Rule | Where it is tested |
| --- | --- |
| Working days are added and counted | `working_days_are_added_and_counted` in `business_days/business_calendar.rs` |
| A business that is always closed has no next working day | `a_business_that_is_always_closed_has_no_next_working_day` in `business_days/business_calendar.rs` |
