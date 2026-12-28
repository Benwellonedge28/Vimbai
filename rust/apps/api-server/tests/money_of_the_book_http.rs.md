# money_of_the_book_http.rs

## As built, 2026-12-27

The proof the roadmap asks for in P16, step 1. Each test goes over HTTP to an engine with an empty store.

| Test | What it proves |
| --- | --- |
| `a_book_in_yen_sells_in_whole_yen` | A yen Book refuses an invoice with half a yen, then raises, posts, reports and is paid for whole yen |
| `a_book_in_dinars_sells_to_the_third_decimal_place` | The same for 1234567890123.456 Kuwaiti dinars, with every digit kept |
| `a_book_is_not_opened_in_money_nobody_knows` | An unknown currency is refused and leaves no Book behind |
| `the_catalogue_says_which_money_has_ended` | The lev has ended and the euro replaced it |
| `the_catalogue_says_where_money_is_used_and_who_issues_it` | The rand has three countries, a money that ended has none, and an issuer that is not on record is not made up |
| `the_catalogue_says_what_cash_there_is_and_where_old_money_goes` | The notes and coins of the dollar, the exchange of the lev, and the cash step of Canada |
| `cash_that_was_rounded_clears_the_whole_debt_and_the_cent_is_kept_apart` | 12.34 dollars received as 12.35 and 10.02 paid as 10.00: the ledger, and what is refused |
| `cash_is_not_rounded_where_nobody_does` | US dollars have no cash step |
| `a_till_keeps_every_place_of_its_money` | 1.234 dinars at a till |
| `a_report_in_whole_yen_is_not_divided_by_a_hundred` | 1500 yen reported by Stripe, and a report in dollars that is refused |
| `the_catalogue_tells_signs_and_other_names` | The dollar, the pound, the naira, and a dinar without a sign |
| `a_community_may_keep_money_of_its_own` | Hours of work, six requests that are refused, and no rate until one is stated |
| `a_token_is_known_by_its_contract_and_is_never_the_dollar` | A stablecoin has no rate to the dollar; bitcoin is known by its network |
| `a_book_changes_its_money_and_its_entries_stay_as_they_were` | Two changes, a new entry and a correction: the journal is not touched and the trial balance is right after each |
| `the_rate_a_law_fixed_need_not_be_typed` | A lev Book moves to the euro at 1.95583 without a rate being sent |
| `the_settings_route_does_not_read_old_figures_as_new_money` | The settings route needs the rate too, and the change is dated |
| `a_year_that_saw_a_change_of_money_closes` | A year with a rate of one third in it closes and leaves sales at nothing |
| `an_asset_goes_on_in_the_new_money_and_an_old_month_is_posted_in_the_old` | An asset, its depreciation and its register before and after a change, on two stores |
| `a_prepaid_month_is_used_up_in_the_money_that_was_paid` | Three months of insurance paid in dollars are released after a change, and nothing is left over |
| `petty_cash_and_appropriations_carry_on_in_the_new_money` | A fund's balance and an appropriation are added to in the new money; a fund can be changed |
| `a_plan_is_compared_in_the_money_the_book_keeps_now` | A budget in dollars against spending in both moneys; a plan in euros is refused |
| `what_was_begun_before_a_change_is_posted_in_the_money_it_was_begun_in` | A pay run, a draft and a stock adjustment made before a change |
| `an_entry_cannot_claim_money_the_book_never_kept` | An entry in euros is refused, one in the old dollars is taken |
| `cash_and_invoices_follow_the_books_money` | A cash balance is turned and added to; an invoice stays in the money it was raised in |
