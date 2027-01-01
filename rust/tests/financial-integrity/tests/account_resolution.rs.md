# account_resolution.rs

ADR-015 from outside the crates that follow it: the acceptance tests of `docs/architecture/posting-account-resolution.md`.

| Test | What it shows |
| --- | --- |
| `missing_control_mapping_refuses_without_writing` | Each of the thirteen purposes no posting may open (control, money and owners' accounts) is refused with the setting to make, and the chart is left as it was |
| `rehearsal_and_rollback_leave_the_chart_unchanged` | A rehearsal says which account it would open and opens none; a fact refused after its account was planned leaves the chart as it was |
| `concurrent_retries_create_one_provisional_account_and_one_entry` | Eight facts naming the same new cost at once, on SQLite, open one provisional account and all eight post to it; a retry of the same reference is refused |
| `..._on_postgres` | The same on PostgreSQL; needs `VIMBAI_TEST_POSTGRES` |
| `reclassification_posts_a_transfer_without_rewriting_history` | A provisional account's balance moves to a named one by a posted transfer; the earlier entries stay as they were, the chain stays valid, and the same move twice moves nothing |
