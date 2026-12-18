# period_access.rs design contract

**Batch 061 implementation handoff reconciliation.** Treat Accounting close and Security period policy as separate authoritative facts; only a separately permitted bounded reopen admits named corrections. See [operation contracts](../../../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-097 · **Owner lane:** Security · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/security/src/ledger_security/period_access.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Match exact period target and transition against current scoped decision and generation.

## Boundary and compatibility

Security verifies protective inputs and decisions. It does not own downstream effect state. This proposal cannot replace the unresolved local governing Security contract. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

LedgerPeriodTransitionUnqualified prevents mutation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-097-A1

Close approval cannot authorize reopen or another period. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
