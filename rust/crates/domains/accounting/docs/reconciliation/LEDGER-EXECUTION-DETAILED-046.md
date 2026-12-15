# Ledger execution detailed reconciliation 046

Source: `rust/crates/domains/accounting/src/ledger_book.rs`, commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`, blob `b731637df0705af6ef46e90deb17a36e310a53f0`, characters 115001–125000; next 125001. Subsidiary journal EOF reached in 045. These are inspected test definitions, not executed tests.

## Preservation and migration
- `a_ledger_opens_with_what_happened_before_its_window`: opening 100, movements -30 and +5, closing 75. Preserve signed movements and interval boundaries.
- `a_ledger_with_no_start_opens_on_nothing_and_counts_each_movement_once`: opening zero, 100+30=130, not 260. Preserve whole-history semantics; explicitly distinguish imported opening postings from a separate opening snapshot.
- `the_general_ledger_runs_every_account_over_one_window`: asset opening 100, credits 75, closing 25; revenue closing -75; period debits and credits both 75. Preserve actual assertions; introductory source comment claiming closing 75 is inconsistent with assertions. Correct documentation, not financial results.
- `the_general_ledger_says_so_when_the_window_does_not_balance`: report 10 debit and zero credit, false. This is a deliberately corrupt read fixture, not permission to commit an unbalanced journal.
- `the_general_ledger_leaves_out_what_has_not_been_posted`: preserve zero movements and existing quiet account row.
- `the_general_ledger_narrows_to_the_account_it_was_asked_for`: preserve filter; scoped debit/credit equality is not a whole-book integrity assertion.
- `the_general_ledger_refuses_an_account_the_chart_does_not_hold`: distinguish unknown from known empty, unavailable and unauthorized.
- `one_account_reads_the_same_in_the_general_ledger_as_in_its_own`: preserve equivalence with identical scope and snapshot; current test uses separate scripted reads, not evidence of concurrent consistency.

## Target contract
Ledger Services owns authoritative indexed movements, balances and completeness evidence; Accounting owns statement meaning and policy. Use a common snapshot identifier, effective interval, recording watermark, chart revision and authorization scope. Stable ordering includes authoritative posting and line identity. Pagination must not silently truncate totals; distinguish page totals from complete totals. Report scoped balance differences separately from whole-book integrity; never certify a filtered report as a full-book proof. Preserve exact Money and declared Common calendar contracts; no duplicate arithmetic or upstream changes. Unknown or partial snapshots must carry explicit status, never silently zero-fill. Runtime and sync own execution and replication. No consumer names or hardcoded domain dispatch. Legacy JSON shapes remain compatible until explicit migration. FakeGraph evidence does not establish durable adapter atomicity.
