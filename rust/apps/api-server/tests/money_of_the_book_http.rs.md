# money_of_the_book_http.rs

## As built, 2026-12-27

The proof the roadmap asks for in P16, step 1. Each test goes over HTTP to an engine with an empty store.

| Test | What it proves |
| --- | --- |
| `a_book_in_yen_sells_in_whole_yen` | A yen Book refuses an invoice with half a yen, then raises, posts, reports and is paid for whole yen |
| `a_book_in_dinars_sells_to_the_third_decimal_place` | The same for 1234567890123.456 Kuwaiti dinars, with every digit kept |
| `a_book_is_not_opened_in_money_nobody_knows` | An unknown currency is refused and leaves no Book behind |
| `the_catalogue_says_which_money_has_ended` | The lev has ended and the euro replaced it |
| `a_book_changes_its_money_and_its_entries_stay_as_they_were` | Two changes, a new entry and a correction: the journal is not touched and the trial balance is right after each |
| `the_rate_a_law_fixed_need_not_be_typed` | A lev Book moves to the euro at 1.95583 without a rate being sent |
| `the_settings_route_does_not_read_old_figures_as_new_money` | The settings route needs the rate too, and the change is dated |
| `a_year_that_saw_a_change_of_money_closes` | A year with a rate of one third in it closes and leaves sales at nothing |
| `cash_and_invoices_follow_the_books_money` | A cash balance is turned and added to; an invoice stays in the money it was raised in |
