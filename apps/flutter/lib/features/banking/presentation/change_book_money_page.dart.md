# change_book_money_page.dart

## As built, 2026-12-27

Shows which money the Book keeps and every change of it, and changes it. Opened from the page of currencies.

| Rule | Where it is tested |
| --- | --- |
| It says that what is recorded stays as it was, sends the rate exactly as typed, and shows the answer of the engine | `the rate is sent as typed and the change is shown` |
| The rate can be given the other way round | `the rate can be said the other way round` |
| A rate that is no number is not sent. A refusal is shown in the engine's words, and the old money stays | `a refusal is said and the old money stays` |

The tests are in `apps/flutter/test/features/banking/change_book_money_test.dart`.
