# cash_flow_schedule.rs design contract

**Batch 074 implementation handoff reconciliation.** Retain legacy cash-flow schedule semantics; use separate contractual installments, qualifying cash, and posted-balance views. See [operation contracts](../../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-037 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/cash_flow_schedule.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Version effect-dated classification schedules and account for each eligible movement exactly once.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CashFlowScheduleOverlap blocks dual incompatible allocation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-037-A1

Two applicable categories overlap; no duplicated cash movement. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Separate provided zero from absent scheduled flow

### Ownership

This file owns Exact schedule projection.

### Does not own

This file does not own Investment recognition, ledger or movement.

### Invariants

Legacy build entries enumerates inflow years and fills absent outflows with zero; standalone shape pads lists. Qualified projection preserves source coverage and explicitly marks omitted years.

### Integration

~~~text
Frozen versioned project figures
   ↓
Separate provided zero from absent scheduled flow
   ↓
Accounting schedule consumers
~~~

### Scalability

Stream ordered periods.

### Determinism

Pin cut and configured period mapping.

### Resource safety

No implied zero from unavailable source.

### Errors

MissingPeriod, UnitMismatch.

### Serialization

Amounts with presence marker and requested profile.

### Testing

**Proposed; NotRun.** USD100 expected pool, evidenced outbound USD80; unknown USD20 is unapplied, not fabricated.
