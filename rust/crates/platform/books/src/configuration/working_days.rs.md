# configuration/working_days.rs

## As built, 2026-12-27

The working week, the holidays and the open days of a Book, as `BOOK_WORKING_DAYS`. A row that is taken away stays, with who did it. A Book that never said which days it works has no working days, and nothing is assumed.

| Rule | Where it is tested |
| --- | --- |
| A holiday can follow another calendar | `a_holiday_can_follow_another_calendar` in `rust/apps/api-server/tests/time_zone_http.rs` |
| A Book that never said has none, and none of another Book | `a_book_that_never_said_has_no_working_days_and_nobody_elses` |
| A later week leaves the days before it | `a_later_week_leaves_the_days_before_it` |
| Every kind of holiday is kept and can be taken away | `every_kind_of_holiday_is_kept_and_can_be_taken_away` |
| A day the business opens all the same | `a_day_the_business_opens_all_the_same` |
| What cannot be is refused and not kept | `what_cannot_be_is_refused_and_not_kept` |
