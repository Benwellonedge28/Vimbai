# month_end.rs

Runs the two rules every Book starts with, through the worker, on a real SQLite store.

| Test | What it proves |
| --- | --- |
| `the_month_closes_with_its_depreciation_in_the_ledger` | The entry is posted in the month, then the month closes. Repeated over twenty Books, because rule ids are random and once decided the order. The next month follows. |
| `a_month_whose_depreciation_cannot_be_posted_is_left_open_and_the_owner_is_told` | With no depreciation account, nothing is posted, the month stays open, and the notice names the asset. |

Last run on 2026-12-26: both passed.
