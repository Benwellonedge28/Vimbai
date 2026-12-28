# cashbook.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The cash book: accounts with money, what moved in them, and the cash position.

| Rule | Where it is tested |
| --- | --- |
| Sums and balances are added up from every entry, not only the newest 10,000 | `the_balance_of_the_cash_book_is_added_up_to_the_last_entry` |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| An account or entry that names no currency is in the Book's own. An entry in another currency needs its rate; until 2026-12-27 it was counted one for one | The Book's own: `document_currency.rs`, `a_record_that_names_no_money_is_in_the_books_own`. The refusal without a rate: `an_entry_in_another_currency_needs_its_rate` |
| Balances and base amounts are in the money the Book keeps now; each record says which money it was kept in | `cash_and_invoices_follow_the_books_money` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST6-027 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cashbook.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Build scoped ordered view from qualified cut and owner receipts, distinguishing pending, posted and reversed movements.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CashbookCutIncomplete blocks certified balance. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-027-A1

One missing page prevents completeness regardless of totals on visible page. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 101 readiness rider: Cash status and already-booked cash

[Review scope](../../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `8e98c1e6add281662bbd5816cf65f3da6ed21677`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cashbook state is not in itself durable receipt evidence; qualified postings need independent owner proof.

**Typed input and preconditions:** OutsideMovement, ExistingClearingOrDirectReceipt, Approval, ExpectedCapacity.

**Required result:** If qualified posting exists, link original or use exact approved clearing counterpart; select only one branch.

**Failure/no-effect boundary:** A status patch or equal amount cannot prove cash not previously credited; ambiguous settlement stays held.

**Acceptance cases (NotRun):**

- B101-11-A: USD15 previously in clearing is applied against that clearing without extra cash debit.
- B101-11-B: Unverified cash history leaves no new effect or payout.


## Batch 105 readiness rider: Reconcile stored and posted-only balances on their own bases

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8e98c1e6add281662bbd5816cf65f3da6ed21677`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cashbook owns stored cash view; Accounting interprets posted-only summary.

**Typed input and preconditions:** CashAccountId, Cut, posted/pending row set, native currency, stored base money and original rate metadata..

**Required result:** Keep both views and their independently sourced exact evidence; preserve provisional status and rate provenance. Compare stored-to-stored and posted-to-posted.

**Failure/no-effect boundary:** No auto-fix based on comparing different bases; no FX refresh. Missing pending row blocks lineage even if posted totals equal.

**Acceptance cases (NotRun):**

- B105-11-A: Synthetic stored120 versus posted100 with pending20 keeps both views as distinct facts.
- B105-11-B: Native 40 and stored rate1.25 retain base50; old unverified rate evidence stays unverified.


## Batch 114 readiness rider: Separate Book cash effect from allocation and reversal

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8e98c1e6add281662bbd5816cf65f3da6ed21677`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cashbook and Ledger Services

**Typed input and preconditions:** BookScope, cash account, exact amount, currency, original observation and posted receipt; pinned stored balance and posted summary have different inclusion rules..

**Required result:** Qualified payments retain cash effect receipt and separate AP application. Corrections use distinct approved reversal with independent effect, not mutable reclassification.

**Failure/no-effect boundary:** Pending movements and legacy balance changes never reduce qualified AP. Do not replay void over same original effect.

**Acceptance cases (NotRun):**

- B114-02-A: Opening100 plus pending debit30 produces legacy stored130 and posted close100, not an inconsistency to auto-fix.
- B114-02-B: Posted cash out30 without verified bill allocation keeps AP unchanged.


## Batch 115 readiness rider: Only confirmed cash movement can settle a payroll liability

[Review scope](../../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md). Existing design and scoped repository observations reconciled in this payroll and reimbursement packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8e98c1e6add281662bbd5816cf65f3da6ed21677`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Cashbook observes cash; payroll allocation and ledger owner apply liability

**Typed input and preconditions:** BookScope, posted cash receipt, external observation ID, payee/ref at approved disclosure level, related obligation and exact amount; pinned pending cash can affect stored view but not posted summary..

**Required result:** Store observed cash state separately from qualified settlement/liability application. Idempotent application consumes remaining withheld/net/reimbursement balance independently.

**Failure/no-effect boundary:** Status, reference or same amount is not matching owner proof. Do not erase already recognized expense.

**Acceptance cases (NotRun):**

- B115-04-A: Visible legacy stored balance changes on pending USD30 row but qualified liability remains 45.
- B115-04-B: Qualified exact application of USD30 reduces eligible reimbursement to 15; repeating same effect yields same result.


## Original cashbook post on unknown outcome

### Ownership

This file owns Exact cashbook admission.

### Does not own

This file does not own Provider transfer or AP matching.

### Invariants

Preserve separate pending entry and posting; only original verified owner result qualifies posted.

### Integration

~~~text
Scoped authorized entry
   ↓
Original cashbook post on unknown outcome
   ↓
Cashbook projection and Ledger
~~~

### Scalability

Page original references.

### Determinism

Pin scope and original exact digest.

### Resource safety

No retry with fresh ID.

### Errors

OutcomeUnknown, DigestConflict.

### Serialization

Entry and qualified journal receipt IDs.

### Testing

**Proposed; NotRun.** Lose posting reply and resolve same USD30 result once.


## Future owner-local planned module boundary (NotRun)

Preserve the sole active source and its behavior at `rust/crates/domains/accounting/src/cashbook.rs`. The following exact planned facade at pinned design line 1030 documents a possible future split, not a runtime migration or second active module. Its direct interfaces are receipts.rs, payments.rs, transfers.rs, petty_cash.rs, cash_equivalents.rs, balances.rs, reconciliation.rs. All child contracts are present in their owner planned directories. This facade describes metadata only; no financial, registry, security, or authority effect follows from importing the surface.

Proposed owner-local qualification (NotRun): A readback receives two externally supplied movement observations with distinct source intervals; retain both, without representing either as an applied cash balance change.

Archived historical acceptance: - **ACC102-07 (NotRun).** Given: Two bank rows share reference, date and USD 20 amount and neither has a unique attachment. Expected: Return ambiguous, preserve exact residual and open discrepancy, and neither apply nor claim settlement.

### Ownership

This file owns the `cashbook/mod` Accounting contract for the scoped cashbook reconciler. Planned source: `rust/crates/domains/accounting/src/cashbook/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose cashbook treatment and reconciliation while avoiding custody or payment initiation.

Group qualification: Settlement evidence and accounting application must be proven independently.

### Integration

```text
verified cash observations and canonical ledger evidence
   ↓
rust/crates/domains/accounting/src/cashbook/mod.rs
   ↓
scoped cashbook reconciler
```

Logical roles: CashSource, ReportCut, ExactPosition, MatchStatus. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `cashbook` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry CashSource, ReportCut, ExactPosition, MatchStatus with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC102-07 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/cashbook.rs` to the master-planned future façade `rust/crates/domains/accounting/src/cashbook/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:1030`). The current flat module remains the single active implementation. Current source SHA-256: `52a37be14798444f4a4a276fb355b0ca14709d5a6a17a6bbfb1a37a7c54c6a8a`, predecessor design SHA-256: `3267b5b700ba056530a8c554ea7ac8cbd7f02d8b5877716334e0550f1d3743d3`. The current owner contract describes: Build scoped ordered view from qualified cut and owner receipts, distinguishing pending, posted and reversed movements.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 7 of 7 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `cashbook.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_account` (L56), `list_accounts` (L189), `get_account` (L217), `update_account` (L226), `account_by_code` (L271), `create_entry` (L307), `entry_fields` (L323), `list_entries` (L370), `get_entry` (L418), `post_entry` (L427), `void_entry` (L444), `summary` (L468), `create_reconciliation` (L536), `list_reconciliations` (L589), `get_reconciliation` (L615), `complete_reconciliation` (L624), `outstanding_items` (L666), `create_cash_flow_entry` (L707), `list_cash_flow` (L733), `cash_flow_summary` (L806), `cash_position` (L848), `cash_position_history` (L899), `created_or_null` (L948).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
cashbook flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`receipts.rs.md`](cashbook/receipts.rs.md) (SHA-256 `7fddfb9c979177c9496c01d84808c229bf10aa3fcbc5ce64e5ce93b98c24f317`).
- [`payments.rs.md`](cashbook/payments.rs.md) (SHA-256 `e5c975b2296bbb576443cddb185c8d63e13358c3f6af75895fb3011565281d27`).
- [`transfers.rs.md`](cashbook/transfers.rs.md) (SHA-256 `2b645259b8e517c3f23cacce4e42b4a9d5369961a5fc54c57e1c3f0a7f54cc1f`).
- [`petty_cash.rs.md`](cashbook/petty_cash.rs.md) (SHA-256 `91b83cfb089abddd727d6b1cf6769c500edb324ac0b4198d97c52d681da4e512`).
- [`cash_equivalents.rs.md`](cashbook/cash_equivalents.rs.md) (SHA-256 `3329c37d34e60bad1415332daa16ef1965a51891f8a2893131b478c4b34d2f16`).
- [`balances.rs.md`](cashbook/balances.rs.md) (SHA-256 `770d8d9b256f203422fc5bd12e061385bce75899080566cb5294a2d390023661`).
- [`reconciliation.rs.md`](cashbook/reconciliation.rs.md) (SHA-256 `869f8e62d0d4cc31569b9cdd591d28ab613429ce8f3009bc68c4524643c2d12f`).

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

**Proposed EXT142-FACADE-4273 (NotRun).** Compare the pinned `create_account` declaration at source line 56 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_new_account_opens_at_its_opening_balance_whatever_else_was_sent`, `an_account_code_may_only_be_used_once`, `a_debit_raises_the_account_and_a_credit_lowers_it`, `a_foreign_entry_is_converted_before_it_touches_the_balance`, `the_summary_counts_only_posted_entries_but_counts_every_entry`, `a_void_reverses_the_balance_and_can_be_reversed_twice`, `a_reconciliation_takes_the_statement_balance_plus_its_adjustments`, `completing_a_reconciliation_reconciles_the_entries_it_names`, `the_cash_flow_summary_keeps_variance_and_net_change_the_way_they_were`, `the_cash_position_groups_by_type_and_currency`, `the_history_runs_from_zero_one_day_at_a_time`, `a_page_size_and_a_filter_read_from_a_query_string_are_honoured` No source migration, build, or runtime acceptance was performed.
