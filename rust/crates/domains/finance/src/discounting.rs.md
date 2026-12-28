# discounting.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A flow is discounted once for every year | `a_flow_one_year_out_is_discounted_once`, `a_flow_three_years_out_is_discounted_three_times` |
| A residual comes with the last flow | `the_inflows_carry_a_residual_in_its_final_year` |
| A rate of -1 and an empty series are refused | `a_rate_of_minus_one_is_refused_rather_than_dividing_by_nothing`, `an_empty_series_is_refused` |
| `/npv` takes its rate as a percentage and answers in text | `the_realtime_engine_takes_its_rate_as_a_percent` |

**Contract:** TRUST9-049 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/discounting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve explicit rate convention, valuation date, currency and qualified provider before presenting discounted view.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DiscountConventionMissing refuses arbitrary period conversion. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-049-A1

Annual quote without compounding convention cannot substitute nominal monthly rate. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Discounting

### Ownership

This file owns Discounting evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Preserve legacy arithmetic wire values while qualifying a current valuation only by original rate edition, expected fiscal timing and explicit cash-flow basis.

### Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Discounting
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

**Proposed; NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent. Additional module case: Replay unchanged worth_today response at original scoped cut and compare strengthened qualification independently. Hold result numerically equal while removing one original cost, source or method basis; reject equivalent qualification. Expected: Preserve legacy arithmetic wire values while qualifying a current valuation only by original rate edition, expected fiscal timing and explicit cash-flow basis.
