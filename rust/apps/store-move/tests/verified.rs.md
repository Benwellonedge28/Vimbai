# verified.rs

The acceptance tests of [`docs/architecture/verified-store-cutover.md`](../../../../docs/architecture/verified-store-cutover.md). Each uses a
business Book with a chart and two years of wages, which is more than one batch of records.

| Test | What it shows |
| --- | --- |
| `cutover_refuses_a_dump_capped_below_the_actual_record_count` | A plan whose limit is below the largest kind is refused, and one that fits is not |
| `resume_after_interruption_keeps_sequence_and_evidence_complete` | A move stopped after 120 records cannot be mixed with another move, is taken up again, matches the source and lists the journal in the same order with a valid chain |
| `resume_after_interruption_into_postgres_keeps_sequence_and_evidence_complete` | The same into PostgreSQL; needs `VIMBAI_TEST_POSTGRES` and skips without it |
| `a_resumed_move_against_a_changed_source_is_refused` | A source that posted more wages after the move stopped is not taken up again |
| `a_digest_or_trial_balance_mismatch_blocks_switching` | A journal line changed by a fraction of a cent after it arrived is named by its digest and its Book's trial balance, and the receipt blocks the switch; a rehearsal never switches |
