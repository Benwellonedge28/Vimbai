# configuration/financial_year.rs

## As built, 2026-12-27

When the financial years of a Book start. A Book that never said has January to December. Each change is a record that is written once (`BOOK_YEAR_CHANGE`). The owner decided on 2026-12-27 that a year may start on any day of a month. The months of the Book then start on that day too.

| Rule | Where it is tested |
| --- | --- |
| Calendar years until the Book says otherwise, and each Book has its own | `a_book_has_calendar_years_until_it_says_otherwise` |
| A year may start on any day of a month | `a_year_may_start_on_any_day_of_a_month` |
| Months between two kinds of year have to go somewhere | `months_between_two_kinds_of_year_have_to_go_somewhere` |
| A change that cannot be is refused and not kept | `a_change_that_cannot_be_is_refused_and_not_kept` |
| Of two changes at the same moment one is told to look again | `of_two_changes_at_the_same_moment_one_is_told_to_look_again` |
