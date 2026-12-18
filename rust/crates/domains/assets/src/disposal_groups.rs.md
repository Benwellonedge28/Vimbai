# disposal_groups.rs design contract

**Batch 059 implementation handoff reconciliation.** Group membership, impairment test and sold projection are not individual custody, posting or cash receipts. See [operation contracts](../../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST8-039 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/disposal_groups.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Group only admitted assets under explicable versioned criteria; keep each exact identity and retain charge/reporting history.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetGroupScopeConflict forbids foreign membership. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-039-A1

Asset appears under two groups with incompatible active scopes; conflict recorded rather than double counting. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
