# subsidiary_journals.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The journals beside the general ledger, and the ledgers of customers, suppliers, assets and stock.

| Rule | Where it is tested |
| --- | --- |
| The ledgers of customers and suppliers add up every document, not only the newest 2,000. The asset ledger reads every asset | `the_ledgers_are_added_up_to_the_last_document` |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| A journal line that names no currency is in the Book's own, and what a foreign bill still owes is rounded to its places | `document_currency.rs`: `a_record_that_names_no_money_is_in_the_books_own` |
| A receipt may say `cash_received`, and a payment `cash_paid`, when the total was rounded because it was paid in cash. See `cash_rounding.rs.md` | `cash_that_was_rounded_clears_the_whole_debt_and_the_cent_is_kept_apart` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST6-037 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/subsidiary_journals.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Trace original receipt identities to control totals at one cut; distinguish pending/rejected from qualified effects.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SubsidiaryJournalCoverageGap blocks completeness. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-037-A1

Duplicate file reference counted once and missing receipt blocks reconciliation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Treat purchase-return compatibility signs as historical

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Accounting policy and ledger owner

**Typed input and preconditions:** Original BillLine and AP receipt, return disposition, exact tax/currency basis, expected open amount, period and approval. Pinned purchase return uses legacy chart/sign mapping and subsidiary balance output does not track applications..

**Required result:** Retain compatibility and original journal snapshots; protected credit applies current explicit rule and linked amount independently from physical return. Verify exact signs and owner obligations.

**Failure/no-effect boundary:** Do not infer net reduction from a legacy return label or write off obligations automatically.

**Acceptance cases (NotRun):**

- B114-08-A: Qualified USD20 vendor credit against USD100 open leaves USD80 without inferred cash movement.
- B114-08-B: Legacy purchase-return record remains as historical but cannot qualify using sign assumptions opposed to its actual recorded journal.


## Subsidiary purchase effect idempotency and exact source lineage

### Ownership

This file owns qualified subsidiary purchase recognition and repair of its projection.

### Does not own

This file does not own issuing supplier obligation evidence, moving cash or rewriting ledger lines.

### Invariants

Keep existing subledger compatibility. A qualified purchase operation joins stable accepted source fact and exact intent to Ledger Services receipt before marking posted. A changed amount or account under original identity is conflict, not new liability. Correct through separately authorized source edition and accounting reversal/amendment, retaining original relationships.

### Integration

~~~text
Accepted purchase fact and exact posting receipt
   ↓
Subsidiary purchase effect idempotency and exact source lineage
   ↓
Subsidiary ledger and reconciliation
~~~

### Scalability

Page purchases by stable owner cut with missing receipts explicitly separate from posted totals.

### Determinism

Freeze source ID, acceptance edition, authoritative posting intent and operation identity.

### Resource safety

Use exact Money and recovery read-back after interruption; do not replay a new journal to repair a failed view update.

### Errors

SourceIntentConflict, PostingReceiptMismatch, ProjectionUnresolved.

### Serialization

Scoped document/line and source evidence identities, exact intent and receipt lineage.

### Testing

**Proposed; NotRun.** Same eligible purchase twice returns one original receipt. Changing USD 20 to USD 25 under the same operation conflicts; no second liability appears.


---

## Candidate 111: planned canonical flat-root migration design

# Ownership

This file owns the planned `src/subsidiary_journals/mod.rs` responsibility in the [Accounting design](../ACCOUNTING-DESIGN.md). Route qualified commands through existing ledger intent boundary, never duplicate authoritative journal storage.

The Rust file is not present at the pinned baseline.

Future planned module rust/crates/domains/accounting/src/subsidiary_journals/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 657.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Route qualified commands through existing ledger intent boundary, never duplicate authoritative journal storage. Inputs carry the relevant `JournalPurpose, SourceId, EffectId, BookScope, Lines` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: The planned facade composes typed views with original source and effect IDs; it never duplicates authoritative records or executes transfers. Exact direct child designs: `adjustment_journal.rs.md`, `general_journal.rs.md`, `journal_classification.rs.md`, `payments_journal.rs.md`, `purchases_journal.rs.md`, `receipts_journal.rs.md`, `reconciliation.rs.md`, `registry.rs.md`, `returns_journal.rs.md`, `sales_journal.rs.md`.

# Integration

```text
Approved economic facts
   ↓
Accounting subsidiary_journals/mod
   ↓
Ledger Services journal intent or confirmed outcome
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unbalanced lines, wrong scope or divergent replay. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `JournalPurpose, SourceId, EffectId, BookScope, Lines` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Synthetic sales and return observations each refer to original source; missing owner receipt remains provisional while verified history persists.

Run [ACC105-12](../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-12) plus a module-specific test for the following rule: Route qualified commands through existing ledger intent boundary, never duplicate authoritative journal storage. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.
