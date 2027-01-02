# statements_agree.rs

The proof the roadmap asks of the ledger's services (P19): the trial balance, the profit and loss and the balance sheet agree
with the entries for any two dates.

| Test | What it shows |
| --- | --- |
| `trial_balance_profit_and_loss_and_balance_sheet_agree_with_the_entries_for_any_two_dates` | Three seeded Books of two years' trading, with refunds bigger than a month's sales, a contra asset, six-decimal amounts and a year's close, posted through Accounting. For 44 pairs of dates each, the ledger's services find no disagreement, and Accounting's net income, trial balance totals and balance sheet totals equal theirs |
| `a_statement_that_left_a_line_out_would_be_caught` | A journal with one revenue line taken out is named as not balancing |
