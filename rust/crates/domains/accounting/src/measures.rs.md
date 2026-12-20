# measures.rs design contract

**Contract:** TRUST7-048 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/measures.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Preserve exact unit, amount and rounding context; compatible aggregation separate from display formatting.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MeasureUnitsIncompatible refuses sums across unit types. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-048-A1

Item count and Money cannot become dimensionless total. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Derived profit with completeness evidence

### Ownership

This file owns financial measure definition and completeness-aware derivation.

### Does not own

This file does not own creating ledger transactions or approving costs.

### Invariants

Legacy default measures define profit as revenue less costs. Under qualification revenue and cost inputs must cover the same scope and as-of cut; unknown cost is not zero. Use exact Money and report verified-zero inputs explicitly. A defined formula without qualified input coverage does not produce an actionable financial measure.

### Integration

~~~text
Frozen recognized amounts and cost-coverage evidence
   ↓
Derived profit with completeness evidence
   ↓
Measures report and dashboard
~~~

### Scalability

Stream complete source aggregates without hiding omitted partitions.

### Determinism

Freeze measure definition and source revisions; a later cost input creates a different view edition.

### Resource safety

Keep source permission constraints and avoid integer or float truncation of exact amounts.

### Errors

CostCoverageMissing, CurrencyMismatch, MeasureInputsInconsistent.

### Serialization

Measure/revision, exact operands, cut, coverage and qualified result or reason.

### Testing

**Proposed; NotRun.** USD 100 revenue and missing cost leaves profit unresolved; checked cost USD 0 produces USD 100 profit at the identified cut.
