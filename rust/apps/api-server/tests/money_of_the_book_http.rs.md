# money_of_the_book_http.rs

## As built, 2026-12-27

The proof the roadmap asks for in P16, step 1. Each test goes over HTTP to an engine with an empty store.

| Test | What it proves |
| --- | --- |
| `a_book_in_yen_sells_in_whole_yen` | A yen Book refuses an invoice with half a yen, then raises, posts, reports and is paid for whole yen |
| `a_book_in_dinars_sells_to_the_third_decimal_place` | The same for 1234567890123.456 Kuwaiti dinars, with every digit kept |
| `a_book_is_not_opened_in_money_nobody_knows` | An unknown currency is refused and leaves no Book behind |
| `the_catalogue_says_which_money_has_ended` | The lev has ended and the euro replaced it |
