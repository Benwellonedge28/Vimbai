# pay_runs_http.rs: a pay run over HTTP

| Test | What it shows |
| --- | --- |
| `a_run_is_opened_approved_posted_and_read_back` | The whole way from a statement to the books. Posting before approval, approving figures that have changed and cancelling a posted run are refused. |
| `another_book_cannot_see_or_move_a_run` | Every address answers 404 for a run in another Book. |

Last run on 2026-12-26: both passed. The rules are on [the Pay runs page](../../../crates/domains/payroll/src/payroll_runs/mod.rs.md).
