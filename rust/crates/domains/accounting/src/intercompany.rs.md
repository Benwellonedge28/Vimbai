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


## Reciprocal group legs and elimination scope

### Ownership

This file owns qualification of a matched pair and separately proposed consolidation elimination.

### Does not own

This file does not own mutating each member's ledger or transferring funds.

### Invariants

Legacy matcher checks exact amount without currency and updates both records before elimination creation. Qualified matching pins entity and reciprocal counterparty, source leg identities, group boundary and same-currency or approved translation basis; equal amounts alone cannot match. Recover intermediate pair state before confirmed group elimination; do not revise member balances.

### Integration

~~~text
Reciprocal member evidence and approved consolidation cut
   ↓
Reciprocal group legs and elimination scope
   ↓
Group consolidation views
~~~

### Scalability

Page candidate legs by eligible group and stream a complete, deduplicated set.

### Determinism

Record both precise leg IDs and approved currency basis; row order never selects among conflicting pairs.

### Resource safety

Guard two-leg matching; a partial update remains unresolved until readback. Use exact amounts and reversible proposed eliminations.

### Errors

ReciprocalLegMismatch, CurrencyBasisMissing, PairEffectUnknown.

### Serialization

Group/member/leg IDs, currency basis and pair revision, separate match and elimination receipts.

### Testing

**Proposed; NotRun.** Two USD 75 legs linked to the wrong entity fail despite equal totals. EUR 75 cannot match USD 75 by equality; first-leg-only write does not qualify.
