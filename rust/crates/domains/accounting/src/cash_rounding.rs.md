# cash_rounding.rs

## As built, 2026-12-27

Some countries have no small coins, so a total paid in cash is rounded. In Canada 12.34 is paid with 12.35. The debt of 12.34 is cleared, 12.35 goes into
the cash box, and the cent goes to the account "Cash Rounding Differences".

| Rule | Where it is tested |
| --- | --- |
| The whole amount is cleared, the cash account moves by the cash, and the difference is a line of its own | `cash_that_was_rounded_clears_the_whole_debt_and_the_cent_is_kept_apart` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| The cash has to be the amount rounded to a recorded step, and only a payment in cash is rounded. Anything else is refused | Same test |
| Where no step is on record for the money, nothing is rounded | `cash_is_not_rounded_where_nobody_does`, same file |
| Halfway between two steps either one is accepted, because countries differ in it | `cash_is_the_nearest_step_and_never_nothing` |
| `country` narrows the steps to those of one country | No test of its own yet |

Nothing is rounded by itself: the request says what cash changed hands, in `cash_received` for money in and `cash_paid` for money out. Without either, the
entry is what it always was. A document in another currency cannot be rounded. The steps are in `rust/crates/common/currency/src/precision/cash_increment.rs`.

The difference goes to the account whose role is `rounding_difference`, or to the one named in `rounding_account`. A Book opened before 2026-12-27 may not
have such an account; it is then told to name one.

The app has no field for this yet, and recording a plain fact ("a customer paid me") does not take it either.
