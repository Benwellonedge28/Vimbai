# progress.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

How the business did over a period, beside the period before.

| Rule | Where it is tested |
| --- | --- |
| A figure of another report that cannot be read is an error; it is not shown as zero | The error itself is not tested here. The figures are, by the tests of this file |

**Contract:** TRUST7-050 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/progress.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track prepared, submitted, known committed, conflicted and unknown separately through durable owner facts.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AccountingProgressUnresolved waits for original owner confirmation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-050-A1

Timeout after submission remains unresolved without new identity. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Progress summary with per-lane qualified receipts

### Ownership

This file owns cross-owner Accounting progress view and classified coverage.

### Does not own

This file does not own worker execution, paying bills or marking a ledger result posted.

### Invariants

Legacy progress reads amounts from multiple summaries and can default missing values. A qualified report freezes required lanes and per-lane owner cuts; successful background runs without receipts remain pending. An independent ledger posting can qualify only its own scoped item. Display current measured zeros separately from absent inputs and do not extrapolate comparison totals.

### Integration

~~~text
Period snapshot plus verified and pending owner outcomes
   ↓
Progress summary with per-lane qualified receipts
   ↓
Progress and business reporting
~~~

### Scalability

Support one stable coverage manifest with bounded lane pages and independent missing outcomes.

### Determinism

Use one report scope and explicit source cut per lane; compare only approved consistent periods.

### Resource safety

Fail partial instead of converting missing facts to money; do not leak inaccessible IDs or nominal totals.

### Errors

LaneUnverified, ComparisonCutMismatch, OwnerReceiptMissing.

### Serialization

Period, expected/qualified lane denominators, lane results, exact amounts and evidence revisions.

### Testing

**Proposed; NotRun.** Three required items, two verified receipts and three successful workers: report two verified, one unresolved, never complete.


---

## Candidate 111: planned canonical flat-root migration design

# Ownership

This file owns the planned `src/progress/mod.rs` responsibility in the [Accounting design](../ACCOUNTING-DESIGN.md). Provide role-scoped accounting progress projection whose labels do not mutate journals or compliance records.

The Rust file is not present at the pinned baseline.

Future planned module rust/crates/domains/accounting/src/progress/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 1508.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Provide role-scoped accounting progress projection whose labels do not mutate journals or compliance records. Inputs carry the relevant `BookScope, WorkItemId, EvidenceCut, Stage, BlockerCode` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: Progress projects observed evidence per obligation and does not mutate or imply final owner effect. Exact direct child designs: `accounting_completion.rs.md`, `compliance_status.rs.md`, `pending_items.rs.md`, `reconciliation_status.rs.md`, `reporting_readiness.rs.md`.

# Integration

```text
Accounting workflow and verified evidence tracker
   ↓
Accounting progress/mod
   ↓
Progress or reporting readiness projection
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unknown result or stale evidence cut. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `BookScope, WorkItemId, EvidenceCut, Stage, BlockerCode` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Three synthetic obligations, one with qualified receipt and two unresolved, produce explicit one of three and matching evidence references.

Run [ACC105-07](../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-07) plus a module-specific test for the following rule: Provide role-scoped accounting progress projection whose labels do not mutate journals or compliance records. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.
