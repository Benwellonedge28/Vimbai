# budget_comparison.dart

## As built, 2026-12-27

[budget_comparison.dart](budget_comparison.dart) puts the ledger's figure for each account beside the budget line that names it. The engine then
compares them. Nothing is added up here except the budgets of lines that share an account.

| Rule | Where it is tested |
| --- | --- |
| A line is compared with what its account did over the budget's dates, and an account that did nothing is a figure of nothing | `each line is compared with what its account did` |
| A line without an account, or with one the chart does not hold, has no actual | `a line the ledger does not hold is sent without a figure` |
| Lines that share an account become one line, so its spending is counted once | `two lines of one account share its one figure` |
| The chart decides whether an account is income | `the chart says what is income, whatever the line was left as` |

The tests are in `test/features/budgeting/budget_comparison_test.dart`.
