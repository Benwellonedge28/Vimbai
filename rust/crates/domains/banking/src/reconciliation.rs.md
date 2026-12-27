# reconciliation.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A bank statement matched against the cash book.

| Rule | Where it is tested |
| --- | --- |
| Every entry of the cash book is looked at, not only the newest 2,000 | Not tested in this file; the reading itself is, by `a_page_seeks_from_a_place_rather_than_counting_from_the_top` in the database part |
| Two amounts that cannot be read are an error. They used to count as zero and so to match each other | `matching_needs_the_same_reference_and_an_amount_within_a_cent` |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |

**Contract:** TRUST9-042 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/reconciliation.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Match exact statement and qualified ledger identity under consistent cut; keep ambiguity distinct from rejected and matched.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankMatchAmbiguous prevents automatic settlement. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-042-A1

Two same-amount credits with differing payer or source identity remain independent. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Treat same-reference match as candidate not effect

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `6aa6fca88271b16542739d3ea534923577620daa`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Banking attachment/reconciliation owner and Accounting

**Typed input and preconditions:** StatementLineId, target account, actual scoped cash row, currency, cut and authoritative match info; pinned legacy uses compatible matching and tolerance..

**Required result:** Keep candidate separate from QualifiedMatch; require alignment and independent authorized reconciliation evidence.

**Failure/no-effect boundary:** Reference similarity or equal amount alone never qualifies and cannot post.

**Acceptance cases (NotRun):**

- B112-19-A: Same reference under wrong account remains advisory only.
- B112-19-B: Empty reference is not auto-matched merely by equal amount.


## Reconciliation candidate set and competing claims

### Ownership

Banking owns statement/cash candidate relationships and the authorized reconciliation result.

### Does not own

It does not own a posting, funds movement, or automatically confirm customer or supplier settlement.

### Invariants

Keep current legacy auto-match response. The qualified path records all eligible identity candidates within the same account, currency and cut before decision. If two candidates still match a single statement line after permitted identity checks, require review; never select by iteration order or amount alone. Separate candidate discovery from the decision committing both references. A statement line or cash row used in an already-qualified claim cannot be reused by a concurrent qualified match; a partial owner write is unresolved until linked records are read back.

### Integration

~~~text
Grouped statement lines and qualified cash record keys
   ↓
Banking candidate set and match-admission boundary
   ↓
Reconciliation review and owner-adjustment evidence
~~~

### Scalability

Record deterministic resumable candidate sets, scoped by Bank account and cut. An incomplete page cannot prove a singleton.

### Determinism

Pin the statement revision, cash source cutoff, account and candidate identity set. Final bindings are per original operation and each consumed row identity.

### Resource safety

Use safe Rust, authorized reads and one guarded owner decision; after partial failure keep prior history and repair via original scope/ID.

### Errors

CandidateSetIncomplete, MatchAmbiguous and RowAlreadyClaimed never assert settled or posted.

### Serialization

Carry statement line ID, candidate IDs, actual account and currency, source cut, authorization/decision ID and original-result receipt.

### Testing

**Proposed; NotRun.** Two eligible cash rows in one account share reference and exact amount: remain ambiguous. Concurrently attempting separate reconciliations of the same cash row yields at most one qualified claim. A missing page cannot turn two candidates into one.


---

## Candidate 106: planned canonical flat-root migration design

# Ownership

This file owns the reconciliation module surface contract for Banking `reconciliation`. The planned target `src/reconciliation/mod.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 1415.

The future planned module rust/crates/domains/banking/src/reconciliation/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BANKING-DESIGN.md) line 1415.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Require compatible tenant/account/currency, direction and semantics before scoring. Equal top candidates stay ambiguous. One-to-many or many-to-many groups must reconcile exact signed totals and prevent double allocation. Residuals stay explicit; do not post from a weak match. Expose declared child interfaces: `bank_reconciliation.rs`, `completion/`, `differences/`, `execution/`, `history/`, `preparation/`, `reconciliation_context.rs`, `reconciliation_definition.rs`, `reconciliation_period.rs`, `reconciliation_policy.rs`, `reconciliation_result.rs`, `reconciliation_scope.rs`, `reconciliation_snapshot.rs`, `reconciliation_status.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](reconciliation.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Future migration is source-compatible and atomic: until one implementation-root replacement is explicitly reviewed, the existing flat source remains authoritative, and the child contracts are inert design-only. Preserve existing public import names and legacy responses; do not infer journal posting from reconciliation labels. Direct child designs (not source): [bank_reconciliation.rs.md](reconciliation/bank_reconciliation.rs.md), [mod.rs.md](reconciliation/completion/mod.rs.md), [mod.rs.md](reconciliation/differences/mod.rs.md), [mod.rs.md](reconciliation/execution/mod.rs.md), [mod.rs.md](reconciliation/history/mod.rs.md), [mod.rs.md](reconciliation/preparation/mod.rs.md), [reconciliation_context.rs.md](reconciliation/reconciliation_context.rs.md), [reconciliation_definition.rs.md](reconciliation/reconciliation_definition.rs.md), [reconciliation_period.rs.md](reconciliation/reconciliation_period.rs.md), [reconciliation_policy.rs.md](reconciliation/reconciliation_policy.rs.md), [reconciliation_result.rs.md](reconciliation/reconciliation_result.rs.md), [reconciliation_scope.rs.md](reconciliation/reconciliation_scope.rs.md), [reconciliation_snapshot.rs.md](reconciliation/reconciliation_snapshot.rs.md), [reconciliation_status.rs.md](reconciliation/reconciliation_status.rs.md).

# Integration

```text
qualified statements, book entries and approved match policy
   ↓
reconciliation module surface
   ↓
reconciliation decisions and exceptions
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MatchAmbiguous`, `ResidualUnresolved`, `SourceUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CandidateId`, `StatementRowId`, `BookEntryId`, `AccountRef`, `Currency`, `ExactAmount`, `MatchEdition`, `OriginalSource`, `Outcome`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic read-side fixture: a stated bank line USD10 links to two same-valued candidate records. Existing compatibility path and future facade both report ambiguity, preserving original IDs and emitting no ledger or payment effects; compare public import names and legacy response shape before any actual migration.


Apply [D](../BANKING-ACCEPTANCE-157.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/banking/src/reconciliation.rs` to the master-planned future façade `rust/crates/domains/banking/src/reconciliation/mod.rs` (master `rust/crates/domains/banking/BANKING-DESIGN.md:1415`). The current flat module remains the single active implementation. Current source SHA-256: `a78d3bc4dc2b48379ccb2f9079c24302fe3d875043e0e4813550a2d09cd6cfbe`, predecessor design SHA-256: `433c1af2ee0c0a67da693f7494d6f31dbbeefd48e4243f1468b015b2dd38e696`. The current owner contract describes: Match exact statement and qualified ledger identity under consistent cut; keep ambiguity distinct from rejected and matched.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 9 of 9 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `reconciliation.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `import_statement` (L107), `list_statements` (L168), `get_statement` (L182), `add_cash_book_entry` (L193), `list_cash_book` (L218), `create_reconciliation` (L249), `auto_match` (L338), `adjustment_journal` (L445), `complete` (L495), `list_reconciliations` (L516), `get_reconciliation` (L536), `outstanding_items` (L547).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
reconciliation flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`bank_reconciliation.rs.md`](reconciliation/bank_reconciliation.rs.md) (SHA-256 `c019f038b7f0084728490f9645c956ebfa0de40efe446d0d8f948fed094774bc`).
- [`reconciliation_definition.rs.md`](reconciliation/reconciliation_definition.rs.md) (SHA-256 `da39178911bec2d4143cdd49ccb2f70a7a35513e2c36c666df354285c4d8bdb9`).
- [`reconciliation_context.rs.md`](reconciliation/reconciliation_context.rs.md) (SHA-256 `807a4ba254399913bdbd685eebab9a26dd4ffb5e7eb24a4b869486b4bd1309d1`).
- [`reconciliation_scope.rs.md`](reconciliation/reconciliation_scope.rs.md) (SHA-256 `88b0bcc282ca7d23df2d6af54e1af5a929682fa9ef7c4368068f24a11242e8c2`).
- [`reconciliation_period.rs.md`](reconciliation/reconciliation_period.rs.md) (SHA-256 `51a6a3a793824ea07fc429c8e18a17e91348ff22cdfcac4e8b33fa882bcfedc6`).
- [`reconciliation_snapshot.rs.md`](reconciliation/reconciliation_snapshot.rs.md) (SHA-256 `e4c1bfbcbe67626352745f7a52b7b62a790de4309647eea574a99c2f66ca15a1`).
- [`reconciliation_status.rs.md`](reconciliation/reconciliation_status.rs.md) (SHA-256 `5bcc09185a1668749bad051479b40875a2a176594c8bb8913a66ab5b798d2413`).
- [`reconciliation_policy.rs.md`](reconciliation/reconciliation_policy.rs.md) (SHA-256 `b412bdec9f675070b7ff782f375c2c869437d9c915f10cff462df8b566b9145a`).
- [`reconciliation_result.rs.md`](reconciliation/reconciliation_result.rs.md) (SHA-256 `a249b1f86363db78ec5325a7895fdf9c467370fbc72e0b6439003961e3b4e212`).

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

**Proposed EXT142-FACADE-4668 (NotRun).** Compare the pinned `import_statement` declaration at source line 107 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_statement_measures_its_own_totals_and_stamps_its_lines`, `a_line_of_an_unknown_kind_is_refused`, `a_cash_book_entry_arrives_unmatched_whatever_the_caller_said`, `a_reconciliation_takes_the_bank_error_off_both_sides`, `an_unexplained_difference_is_the_gap_between_the_two_sides`, `matching_needs_the_same_reference_and_an_amount_within_a_cent`, `what_is_left_over_is_reported_on_both_sides`, `a_reconciliation_that_is_not_the_callers_answers_as_missing`, `the_adjustment_journal_balances_the_bank_against_suspense`, `a_reconciliation_with_nothing_to_adjust_states_an_empty_journal`, `completing_a_reconciliation_records_the_journal_it_posted`, `the_listing_keeps_the_last_twenty_and_narrows_by_state`, `outstanding_items_come_from_the_last_reconciliation_on_the_account`, `an_account_that_was_never_reconciled_reports_nothing`, `the_cash_book_listing_needs_an_account_and_narrows_by_window_and_flag` No source migration, build, or runtime acceptance was performed.
