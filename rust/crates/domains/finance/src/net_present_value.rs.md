# net_present_value.rs design contract

**Contract:** TRUST9-054 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/net_present_value.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve legacy labels as compatibility; qualified profile delegates computations with approved exact date, units and valid zero-rate rules.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

NpvBasisIncompatible prevents ranking different units. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-054-A1

Valid zero-rate qualified case does not reuse legacy gate; differing currencies cannot compare without approved valuation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Comparable investment cash-flow coverage

### Ownership

This file owns preconditions for ranking investment choices by comparable projections.

### Does not own

This file does not own approving investments, rate authority or numerical engine implementation.

### Invariants

Legacy compare can omit missing flow/rate and defaults residual to zero. Qualified ranking first reconciles known required components, assumptions, same comparison currency and valuation convention. A valid explicit zero rate may be evaluated; missing flows or residual eligibility make the projection incomplete, never simply last or tied.

### Integration

~~~text
Versioned plan cash flows and comparable assumptions
   ↓
Comparable investment cash-flow coverage
   ↓
Finance decision-support ranking
~~~

### Scalability

Use a stable evaluation manifest and expose unavailable cases even when ranked cases are paged separately.

### Determinism

Freeze horizon, valuation basis, exact amounts, component completeness and calculation edition; stable IDs order exact ties.

### Resource safety

Keep projection advisory, delegate math and refuse incompatible units.

### Errors

CashFlowIncomplete, BasisMismatch, RateUnavailable.

### Serialization

Scenario ID, evaluation cut, coverage state, cash-flow basis and ranked or unranked outcome.

### Testing

**Proposed; NotRun.** Equal projected USD 50 where one omits required disposal costs: complete case qualifies and incomplete case stays visible but outside ranking. Explicit approved zero rate differs from missing rate.
