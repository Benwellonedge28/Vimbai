# trading_account.rs design contract

**Contract:** TRUST7-054 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/trading_account.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Tie sales, returns, stock and cost to same authorized cut; mark unknown cost separate from exact zero.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TradingCostCoverageIncomplete prevents certified margin. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-054-A1

Sale missing cost remains incomplete and cannot inflate measured margin. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Distinguish missing comparative cost coverage

### Ownership

This file owns Exact gross-profit projection.

### Does not own

This file does not own Inventory mutation and recognition.

### Invariants

Preserve legacy zero percentage when no net sales. Qualified reports distinguish undefined metric from complete zero and never assign unproven costs.

### Integration

~~~text
Frozen sales, returns and accepted costs
   ↓
Distinguish missing comparative cost coverage
   ↓
Trading reports
~~~

### Scalability

Page scoped component rows.

### Determinism

Pin cut and division convention.

### Resource safety

No inferred expense.

### Errors

CoverageIncomplete, UndefinedRatio.

### Serialization

Original component receipts and metric status.

### Testing

**Proposed; NotRun.** USD100 pool with USD80 proved and USD20 unapplied must not claim complete costs.
