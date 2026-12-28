# payback_period.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Payback periods.

| Rule | Where it is tested |
| --- | --- |
| When projects are ranked, an investment that cannot be read is an error; the project was left out before | Not tested in this file; `amount_on` itself is tested in the database part |

**Contract:** TRUST9-055 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/payback_period.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Distinguish approved exact discounted and undiscounted modes and unrecovered by horizon from calculated recovery period.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PaybackProfileUnavailable blocks fabricated period. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-055-A1

Never-recovered fixture cannot produce zero-month result. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Payback period

### Ownership

This file owns Payback period evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Use synthetic dated flows with an equivalent average but different earliest breakeven crossing; keep historical average response separate from independently modeled time-to-cross.

### Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Payback period
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

### Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

### Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

### Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

### Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

### Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

### Testing

**Proposed; NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent. Additional module case: Replay unchanged average_cash_flow response at original scoped cut and compare strengthened qualification independently. Hold result numerically equal while removing one original cost, source or method basis; reject equivalent qualification. Expected: Use synthetic dated flows with an equivalent average but different earliest breakeven crossing; keep historical average response separate from independently modeled time-to-cross.
