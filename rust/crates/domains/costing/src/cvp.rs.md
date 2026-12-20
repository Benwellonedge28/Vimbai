# cvp.rs design contract

**Contract:** TRUST8-061 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/cvp.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Pin fixed costs, exact price and variable costs plus admitted linear range before break-even analysis.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BreakEvenUndefined cannot report finite positive result at nonpositive contribution. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-061-A1

Fixed 100, price 15, variable 10 gives 20 units in qualified model only. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Break-even infeasibility and whole-unit targets

### Ownership

This file owns exact advisory feasibility under approved cost model.

### Does not own

This file does not own changing prices or booking effects.

### Invariants

Preserve legacy null/zero presentation. Qualified positive fixed cost with nonpositive contribution is infeasible, not zero or infinity. For indivisible units with positive contribution report rounded-up feasible output plus exact estimate under explicit policy.

### Integration

~~~text
Approved cost model inputs
   ↓
Break-even infeasibility and whole-unit targets
   ↓
Advisory CVP comparison
~~~

### Scalability

Keep infeasible candidates visible.

### Determinism

Pin exact model revision, units and rounding rules.

### Resource safety

Validate Money and dimensions before comparison.

### Errors

Infeasible, RatioUndefined, ModelMismatch.

### Serialization

Fixed cost, contribution, exact scalar/rounded quantity and status.

### Testing

**Proposed; NotRun.** USD80 fixed and 10 contribution →8 units; zero contribution is infeasible, not zero units.
