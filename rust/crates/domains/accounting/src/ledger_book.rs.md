# ledger_book.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The general ledger: accounts, the journal, drafts, and the statements worked out from them. Since 2027-01-01 a new journal entry is
stamped under format 1 by Ledger Core (`stamp_stored`), with `hash_format` and `ledger_book` stored beside it; an entry stamped before
keeps its old stamp and still verifies, and every check of a stamp tries format 1 for an entry that says so.
Every entry is stamped through Ledger Core's door for stored entries, `admit_stored`: it checks the entry is for this Book, holds to
the ledger's line and balance rules, and, for a reversal, is the whole mirror of the entry it takes back, which `write_posting` is now
given rather than its id. Accounting's own checks run first and give the friendlier reason; the door is the backstop, so an entry the
ledger would refuse is never stamped. A reversal now says the money of the entry it takes back when that entry said one, so the two are
in the same money on their face and not only by the rule that reads it.

| Rule | Where it is tested |
| --- | --- |
| A balance sheet tells the profit of this financial year from that of earlier years not closed yet | `a_year_from_july_to_june_is_traded_closed_and_reported` in `rust/apps/api-server/tests/financial_year_http.rs` |
| A new entry is stamped under format 1, committing its Book; a history that moves from the old stamp to format 1 verifies, and a change after the move is found | `a_history_that_moves_from_the_old_stamp_to_format_one_verifies_and_a_change_after_the_move_is_found` in this file |
| Balances and statements are worked out from every entry of the Book, not only the newest 4,000 | `the_reports_and_the_guard_on_an_account_see_every_entry`, on the store the app uses |
| An account cannot be deleted while any entry uses it, however old. Before 2026-12-26 only the newest 2,000 entries were looked at | `the_reports_and_the_guard_on_an_account_see_every_entry`, on the store the app uses |
| A period holds its whole first and last day, sent as days or as moments. Until 2026-12-27 a sale dated `2026-03-01` was left out of a period sent as `2026-03-01T00:00:00.000` | `a_window_sent_as_moments_still_holds_its_first_and_last_day` |
| The entry that closes a year is not trading, and neither is taking it back. Until 2026-12-27 it took last year's sales off the next year's profit | `closing_a_year_takes_nothing_off_the_next_years_sales` and `taking_back_the_closing_of_a_year_is_not_trading_either` in `year_end_close.rs` |
| The general ledger says beside each account what the business did there, as `activity` | `closing_a_year_takes_nothing_off_the_next_years_sales` in `year_end_close.rs` |
| An account that is changed keeps its id, and what was posted to it stays joined to it. Until 2026-12-27 it was deleted and made again | `an_account_that_is_changed_stays_the_same_account` in `chart.rs` |
| Reports add up in the money the Book keeps now. The list of entries, a correction and the check of the chain read what was recorded, and the list says in which money | `a_book_changes_its_money_and_its_entries_stay_as_they_were` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| An entry may say that it is in a money the Book used to keep (`recorded_in`). That is part of its stamp, and money the Book never kept is refused | `an_entry_cannot_claim_money_the_book_never_kept` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| A draft written before a change of money is posted in the money it was written in | `what_was_begun_before_a_change_is_posted_in_the_money_it_was_begun_in` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST6-034 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/ledger_book.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind accounting reads and proposals to verified tenant Book risk, chart and authority cut; no cross-Book facts mixed.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LedgerBookScopeMismatch reveals no unrelated details. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-034-A1

Equal account names across Books never share statement facts or receipts. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Book-authorized journal proposal

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `b731637df0705af6ef46e90deb17a36e310a53f0`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting interprets chart/tender/period; Ledger Services durable result remains distinct.

**Typed input and preconditions:** OriginKey, BookId, AccountMapRev, ApprovedIntent, PostingOpId, LeaseEpoch.

**Required result:** Bind query or posting preparation to the exact Book/owner scope and signed decision; any protected write uses original operation ID.

**Failure/no-effect boundary:** Do not identify an account by shared label or retain fabricated proof after mixed scope.

**Acceptance cases (NotRun):**

- B101-09-A: Same account name in two Books resolves only inside its authorized chart.
- B101-09-B: Changed intent using the same scoped posting key conflicts.


## Batch 104 readiness rider: Serialize new writes with closing

[Review scope](../../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md). Existing design and scoped repository observations reconciled in this reporting and period-close packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b731637df0705af6ef46e90deb17a36e310a53f0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Ledger Services owns durable commit; Accounting authorizes scope.

**Typed input and preconditions:** BookScope, JournalOpId, BusinessDate, ExpectedPeriodGeneration, optional DraftRevision, EffectDigest.

**Required result:** Atomically append journal and effect receipt and consume only matching draft; validate period generation at the fence rather than relying on preliminary refusal check.

**Failure/no-effect boundary:** Close winner or mismatched draft revision preserves original draft and returns no new effect. Unknown response must use same original ID.

**Acceptance cases (NotRun):**

- B104-12-A: Posting wins and its valid sequence is included in closed watermark.
- B104-12-B: Closing wins, then staged posting fails; original draft remains and no projection or journal was written.


## Batch 114 readiness rider: Bind vendor journal to source and selected period

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `b731637df0705af6ef46e90deb17a36e310a53f0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting prepares interpretation and Ledger Services owns commit

**Typed input and preconditions:** BillId, SourceRevision, exact balanced lines, period generation and OperationId; pinned validates and verifies hash-stamped entries..

**Required result:** At commit verify stable chart and period and append same-scope journal and owner receipt once; current immutable business content remains linked to source.

**Failure/no-effect boundary:** Refuse closed/stale period without moving cash/stock. Legacy hash compatibility is not authority to edit history.

**Acceptance cases (NotRun):**

- B114-03-A: P2 accepted bill produces matching one posted effect and immutable source identity.
- B114-03-B: Period closes before commit, resulting in no durable payable or linked bill effect from attempt.


## Resolve original reversal receipt after interruption

### Ownership

This file owns Protected journal reversal effect.

### Does not own

This file does not own Policy grants or rewriting journal.

### Invariants

Qualified reversal targets exact original entry and reversal intent. Keep forward entry immutable and inspect owner before any replay.

### Integration

~~~text
Approved exact original and reversal digest
   ↓
Resolve original reversal receipt after interruption
   ↓
Ledger Services and authorized readers
~~~

### Scalability

Page linked immutable entries.

### Determinism

Pin debit/credit and target versions.

### Resource safety

No fresh ID on unknown result.

### Errors

OutcomeUnknown, ReversalConflict.

### Serialization

Original entry key and reversal evidence.

### Testing

**Proposed; NotRun.** Lost original reversal reply gives same verified receipt once or stays unresolved.


## Future owner-local planned module boundary (NotRun)

Preserve the sole active source and its behavior at `rust/crates/domains/accounting/src/ledger_book.rs`. The following exact planned facade at pinned design line 643 documents a possible future split, not a runtime migration or second active module. Its direct interfaces are service.rs, book_context.rs, posting_gateway.rs, posting_receipts.rs, account_activity.rs, balance_queries.rs, journal_queries.rs, pagination.rs, snapshot_queries.rs, integrity_status.rs, corrections.rs. All child contracts are present in their owner planned directories. This facade describes metadata only; no financial, registry, security, or authority effect follows from importing the surface.

Proposed owner-local qualification (NotRun): A synthetic book report and its independent evidence reference disagree on cutoff; report unresolved provenance without invoking a posting or changing balances.

Archived historical acceptance: - **ACC102-04 (NotRun).** Given: Ledger append commits but Accounting metadata persistence fails after response loss. Expected: Resolve original operation and verify exact durable receipt; repair metadata without a second journal or inferred rollback.

### Ownership

This file owns the `ledger_book/mod` Accounting contract for the Ledger Services or authorized journal reader. Planned source: `rust/crates/domains/accounting/src/ledger_book/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose Accounting-facing journal orchestration while Core, Services and adapters retain their distinct authorities.

Group qualification: Core validates and adapters commit; legacy statuses are not receipts.

### Integration

```text
versioned Accounting candidate and explicit owner effects
   ↓
rust/crates/domains/accounting/src/ledger_book/mod.rs
   ↓
Ledger Services or authorized journal reader
```

Logical roles: JournalIntent, OriginalOperation, ExpectedCut, CommittedReceipt. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `ledger_book` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry JournalIntent, OriginalOperation, ExpectedCut, CommittedReceipt with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC102-04 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/ledger_book.rs` to the master-planned future façade `rust/crates/domains/accounting/src/ledger_book/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:643`). The current flat module remains the single active implementation. Current source SHA-256: `9dff5f5d8f8b7d0a669f98784e7f8cfa7daaf2067c4165a78db7166f64316ae0`, predecessor design SHA-256: `9340519c0e92e1b16f19717f04e0bdc49c97989780ac4e74ea4a73b8902b89ff`. The current owner contract describes: Bind accounting reads and proposals to verified tenant Book risk, chart and authority cut; no cross-Book facts mixed.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 11 of 11 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `ledger_book.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `CLOSING_ENTRY_MODULE` (L64), `accounts` (L142), `account_by_number` (L148), `create_account` (L167), `get_account` (L198), `list_accounts` (L207), `ROLES` (L217), `update_account` (L248), `delete_account` (L316), `account_balance` (L402), `account_period_activity` (L419), `posted_activity` (L465), `create_entry` (L679), `protected_journal_amount` (L700), `create_protected_entry` (L708), `create_posting_with_receipt` (L773), `post_draft` (L1051), `account_postings` (L1084), `get_entry` (L1185), `list_entries` (L1199), `update_entry` (L1231), `reverse_entry` (L1278), `write_reversal` (L1317), `PreparedReversal` (L1337), `target` (L1344), `posting` (L1348), `debit_total` (L1352), `prepare_protected_reversal` (L1357), `commit_protected_reversal` (L1402), `delete_entry` (L1478), `journal_stamp_matches` (L1506), `verify_chain` (L1528), `verify_journal_snapshot` (L1533), `verify_journal_snapshot_at` (L1538), `ledger_report` (L1612), `SnapshotReport` (L1635), `operation` (L1647), `calculate` (L1662), `general_ledger` (L1800), `trial_balance` (L1896), `income_statement` (L1960), `balance_sheet` (L2015), `cash_flow` (L2128).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
ledger_book flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`service.rs.md`](ledger_book/service.rs.md) (SHA-256 `caecb6bd4c2e136ecec463dc413566757a981b0ad3f025fc2b035603e0f91d06`).
- [`book_context.rs.md`](ledger_book/book_context.rs.md) (SHA-256 `7832f1bc46b90a8b9534be27452884bb7b6cf79eae27890124959f7546e1fb53`).
- [`posting_gateway.rs.md`](ledger_book/posting_gateway.rs.md) (SHA-256 `382520150c80ad6bb9c9c8188efa743d9543ff9bbc6caf64010c9ce6ab988510`).
- [`posting_receipts.rs.md`](ledger_book/posting_receipts.rs.md) (SHA-256 `3361cd9724a945555bc4552bb7b6526bf45fb8b0c4d88e9ed8b5e265f7c38d12`).
- [`account_activity.rs.md`](ledger_book/account_activity.rs.md) (SHA-256 `16a381b9b83fefbb98daf272c27f90802a4e8e8968aebf28058d1a16b25a85c1`).
- [`balance_queries.rs.md`](ledger_book/balance_queries.rs.md) (SHA-256 `1167c9d7eb51ff56d0663d7f5e04329de074eee7e191011d98ddbc9861564309`).
- [`journal_queries.rs.md`](ledger_book/journal_queries.rs.md) (SHA-256 `234be773682976c7226f3973d1a1b37c4517c41cccfb9ab6301312470f668315`).
- [`pagination.rs.md`](ledger_book/pagination.rs.md) (SHA-256 `9c1a87ba133d810aea8d78b9c07f6ed1aa49f9828b05a29556b8abed91229263`).
- [`snapshot_queries.rs.md`](ledger_book/snapshot_queries.rs.md) (SHA-256 `6f770c5930b164f00bd795d8a6991f7ad62e2f3ef58afe7ebe459540288a1d0d`).
- [`integrity_status.rs.md`](ledger_book/integrity_status.rs.md) (SHA-256 `1ffecd29cdd21fd522805dec71b15b48c271361b24324f2ac464cedd500c2690`).
- [`corrections.rs.md`](ledger_book/corrections.rs.md) (SHA-256 `bd0b5e467a89829b0c40a6ffe1bb8f44357e072a4b26109084ab511abcae0df3`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4305 (NotRun).** Compare the pinned `CLOSING_ENTRY_MODULE` declaration at source line 64 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_entry_dated_into_a_closed_month_is_refused_and_the_journal_is_left_alone`, `what_a_period_spent_is_signed_in_each_account_s_own_direction`, `a_draft_moves_nothing_and_a_date_outside_the_period_is_left_out`, `a_sale_is_operating_cash_and_a_loan_is_financing`, `money_out_reduces_the_class_it_came_from`, `buying_equipment_is_investing_not_operating`, `what_was_held_before_the_period_is_the_opening_balance`, `a_draft_moves_no_cash`, `a_book_with_no_cash_account_is_refused_rather_than_shown_as_zero`, `the_cash_book_is_named_beside_the_statement_and_its_disagreement_is_visible`, `a_posted_entrys_lines_are_records_of_their_own`, `an_accounts_postings_are_found_through_the_ledger_edges`, `a_journal_entry_balances_to_the_last_digit`, `an_unbalanced_entry_is_refused_with_both_totals_in_the_reason`, `a_line_may_not_move_both_sides_or_nothing`, `a_balance_counts_only_posted_entries`, `a_trial_balance_puts_a_negative_balance_in_the_other_column`, `the_income_statement_reads_the_period_and_hides_accounts_running_the_other_way`, `the_balance_sheet_lists_every_account_of_its_three_types`, `a_ledger_opens_with_what_happened_before_its_window`, `a_ledger_with_no_start_opens_on_nothing_and_counts_each_movement_once`, `the_general_ledger_runs_every_account_over_one_window`, `the_general_ledger_says_so_when_the_window_does_not_balance`, `the_general_ledger_leaves_out_what_has_not_been_posted`, `the_general_ledger_narrows_to_the_account_it_was_asked_for`, `the_general_ledger_refuses_an_account_the_chart_does_not_hold`, `one_account_reads_the_same_in_the_general_ledger_as_in_its_own`, `an_account_holding_journal_lines_cannot_be_deleted`, `a_created_account_answers_with_the_fields_it_was_written_from`, `an_account_number_cannot_be_taken_twice`, `a_posted_entry_cannot_be_edited_or_deleted`, `a_draft_entry_can_be_deleted`, `an_entry_is_stamped_over_the_stamp_before_it`, `a_chain_of_one_entry_verifies_against_the_genesis_stamp`, `an_entry_stamped_the_old_way_still_verifies`, `a_retroactive_change_breaks_the_chain`, `a_reference_number_is_unique_only_for_the_modules_the_service_checks`, `an_entry_naming_an_account_the_book_does_not_own_is_refused` No source migration, build, or runtime acceptance was performed.
