# intercompany.rs design contract

**Batch 066 implementation handoff reconciliation.** Retain exact-equality legacy output without treating it as bilateral proof; pilot rejects currency mismatch, same direction or missing bound owner evidence. See [operation contracts](../../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST6-033 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/intercompany.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Match scoped legal-entity sides and authoritative counterpart receipts, retain unmatched status distinct from elimination.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IntercompanyMatchIncomplete never substitutes unilateral proof. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-033-A1

Receivable posted without counterpart payable; no certified elimination. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.
