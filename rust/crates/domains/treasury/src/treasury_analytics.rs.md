# treasury_analytics.rs design contract

**Contract:** TRUST9-106 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_analytics.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use qualified metric and permitted source cut; distinguish measured, modeled and unavailable values.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryAnalyticsCoverageGap prevents completeness claim. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-106-A1

Missing scheduled liabilities cannot produce certified runway. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Treasury analytics

### Ownership

This file owns Treasury analytics evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Reconcile qualified source coverage, original currency roles and model cut. Incomplete coverage and zero measured result cannot share a KPI status.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Treasury analytics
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

**Proposed; NotRun.** A position view with one unverified bank balance shows partial coverage. The report remains incomplete and cannot trigger movement or be counted as available liquidity. Additional module case: Replay unchanged kpi response at original scoped cut and compare strengthened qualification independently. Remove one coverage source and report incomplete status rather than qualified zero. Expected: Reconcile qualified source coverage, original currency roles and model cut. Incomplete coverage and zero measured result cannot share a KPI status.
