# lib.rs design contract

**Contract:** TRUST8-063 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/lib.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Expose analysis and costing scope without taking Inventory or Ledger authority.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostAuthorityUnavailable cannot authorize mutation on construction. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-063-A1

Reader may see estimate and cannot change stock or post. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Break-even projection compatibility boundary

### Ownership

This file owns the public read contract for cost-volume-profit projection outcomes.

### Does not own

This file does not own deciding future sales prices, running production, or writing accounting records.

### Invariants

Keep legacy response fields for compatibility, but the qualified projection must distinguish a finite break-even quantity from an infeasible solution at nonpositive unit contribution. A numerically valid legacy placeholder cannot establish successful break-even.

### Integration

~~~text
Frozen unit contribution, fixed-cost basis and eligibility context
   ↓
Break-even projection compatibility boundary
   ↓
Costing planning and advisory readers
~~~

### Scalability

Stream scenario inputs by scoped snapshot; classify resource-limited evaluation as incomplete rather than infeasible.

### Determinism

Pin units, exact fixed cost and contribution; apply the declared whole-unit convention only to finite results.

### Resource safety

Use exact arithmetic; reject incompatible units and prevent division by zero before emitting an amount.

### Errors

NoFiniteBreakEven; InputUnitMismatch; BasisMissing.

### Serialization

Serialize outcome tag independently of quantity, plus exact input values, units and basis revision.

### Testing

**Proposed; NotRun.** USD 80 fixed cost at USD 10 contribution breaks even at 8 units. Zero contribution with positive fixed cost returns no finite break-even, not zero or an estimate.

Provenance: pinned owner source, line 23; original design case `rust/crates/domains/costing/COSTING-ACCEPTANCE-149.md#L`.
