# statements.rs design contract

## As built, 2027-01-01

The trial balance, the profit and loss and the balance sheet, read from the chart and the posted journal and nothing else,
and the checks that they agree with the entries and with each other for any two dates. Nothing here posts.

| Rule | Where tested |
| --- | --- |
| Only posted entries count; a closing entry (`YearEndClose`) is not trading, so the profit and loss leaves it out | `trial_balance_profit_and_loss_and_balance_sheet_agree_with_the_entries_for_any_two_dates` |
| An account whose period ran against its usual side is shown with a negative figure, never left out | `a_period_that_ran_against_its_side_is_shown_and_the_profit_agrees` |
| The balance sheet carries the profit not closed yet under equity, and a contra account reduces its kind | `a_period_that_ran_against_its_side_is_shown_and_the_profit_agrees` |
| `check` names a line to an account the chart lacks, an account of no known kind, an unbalanced entry, an unbalanced trial balance or balance sheet on either day, and a profit that differs from its entries or from the change between the two balance sheets | `a_line_to_an_account_the_chart_lacks_and_an_unbalanced_entry_are_named`, `a_statement_that_left_a_line_out_would_be_caught` |

Accounting's income statement is now worked out here. Until 2027-01-01 it left out an account whose period ran against its
natural side, so a month whose refunds were more than its sales could report a profit that disagreed with its entries.
Accounting's trial balance and balance sheet keep their own code and are compared with these figures for 44 pairs of dates
over three seeded years of trading in `rust/tests/financial-integrity/tests/statements_agree.rs`.

Amounts are exact `Money` throughout; there is no tolerance.
