# progress.rs design contract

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
