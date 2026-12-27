# bookkeeping.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Smaller books beside the ledger, with the comparison of a bank statement against the ledger.

| Rule | Where it is tested |
| --- | --- |
| The balance in the books comes from the lines of every posted entry. Before 2026-12-26 the lines were not read, and the balance was always 0.00 | `a_reconciliation_reads_the_lines_of_entries_a_store_holds` |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| Receipts and payments recorded before a change of the Book's money are read in the present one | No test of its own yet; the reading is tested through `ledger_book.rs` |
| The list is in the money the Book keeps now | No test of its own yet; the reading is tested through `stock_adjustments.rs` |

**Contract:** TRUST6-026 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/bookkeeping.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Translate authorized facts into exact Money proposal with account/period editions and stable operation identity; downstream owner alone confirms canonical outcome.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PostingIntentConflict for same key with altered terms. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-026-A1

Change amount on replay: prior accepted decision preserved and no second effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Keep voucher, fund and Ledger semantics separate

### Ownership

This file owns Book-scoped voucher record.

### Does not own

This file does not own Cash transfer and inferred fund custody.

### Invariants

Preserve documented legacy account/category compatibility separately; voucher receipt alone does not certify balance movement or duplicate posting.

### Integration

~~~text
Authorized original voucher
   ↓
Keep voucher, fund and Ledger semantics separate
   ↓
Ledger and bookkeeping projection
~~~

### Scalability

Page original IDs.

### Determinism

Pin exact gross, profile and scope.

### Resource safety

No fund custody changed by replay.

### Errors

OutcomeUnknown, CategoryUnqualified.

### Serialization

Voucher and journal IDs, independent custody status.

### Testing

**Proposed; NotRun.** Lost USD30 voucher response resolves original only; no second journal.


---

## Candidate 111: planned canonical flat-root migration design

# Ownership

This file owns the planned `src/bookkeeping/mod.rs` responsibility in the [Accounting design](../ACCOUNTING-DESIGN.md). Adapt existing bookkeeping routes while separating capture, qualification, intent and durable-effect observation.

The Rust file is not present at the pinned baseline. [Current bookkeeping.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/bookkeeping.rs): Existing Book-scoped routes include petty cash, bank reconciliation, statement of affairs, capital calculations, control accounts, receipts and payments, single-entry conversion, and profit estimation.

Future planned module rust/crates/domains/accounting/src/bookkeeping/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 617.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Adapt existing bookkeeping routes while separating capture, qualification, intent and durable-effect observation. Inputs carry the relevant `SourceEventId, FactRevision, BookScope, EffectId, ApprovalRef` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: The facade composes record capture, qualification and observed effects without treating a proposal as durable completion. Exact direct child designs: `account_resolution.rs.md`, `accounting_decision.rs.md`, `approvals.rs.md`, `classification.rs.md`, `completion.rs.md`, `corrections.rs.md`, `exceptions.rs.md`, `intent_builder.rs.md`, `measurement.rs.md`, `pending.rs.md`, `recognition.rs.md`, `submission.rs.md`, `transaction.rs.md`, `validation.rs.md`, `workflow.rs.md`.

# Integration

```text
Qualified source event and approval
   ↓
Accounting bookkeeping/mod
   ↓
Accounting intent or operation outcome
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Stale approval, unresolved submit or ambiguous source. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `SourceEventId, FactRevision, BookScope, EffectId, ApprovalRef` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Synthetic item T with classification and measurement but missing owner receipt remains pending; facade returns scoped T and separate stage evidence.

Run [ACC105-02](../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-02) plus a module-specific test for the following rule: Adapt existing bookkeeping routes while separating capture, qualification, intent and durable-effect observation. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.
