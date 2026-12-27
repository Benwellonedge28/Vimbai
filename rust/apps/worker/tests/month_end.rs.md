# month_end.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Rent is posted every month before the month is closed | `rent_is_posted_every_month_before_the_month_is_closed` |

Runs the two rules every Book starts with, through the worker, on a real SQLite store.

| Test | What it proves |
| --- | --- |
| `the_month_closes_with_its_depreciation_in_the_ledger` | The entry is posted in the month, then the month closes. Repeated over twenty Books, because rule ids are random and once decided the order. The next month follows. |
| `a_month_whose_depreciation_cannot_be_posted_is_left_open_and_the_owner_is_told` | When the register cannot work out the charge, nothing is posted, the month stays open, and the notice names the asset. |
| `a_personal_book_has_the_accounts_opened_for_it` | A Book that is not a business gets its depreciation posted too. |
| `months_the_worker_missed_are_made_up_in_order` | Off from November to February: three months charged and closed, and a desk bought in January charged for January only. |
| `months_a_rule_was_switched_off_are_not_made_up` | Switching a rule on again takes up the latest month only. |

Last run on 2026-12-26: all passed.
