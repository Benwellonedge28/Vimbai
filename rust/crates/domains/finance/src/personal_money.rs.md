# personal_money.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A person's income, goals, debts and tax estimate.

| Rule | Where it is tested |
| --- | --- |
| The totals add up every record, and an amount that cannot be read is an error; it is not zero | `income_is_added_up_to_the_last_source_and_an_unreadable_one_is_an_error` |
| A tax band whose limit or rate cannot be read is refused, also when stored; it was taken for the top band before. Rates are ordered as numbers | `a_band_whose_limit_or_rate_cannot_be_read_is_refused_and_rates_are_ordered_as_numbers` |

**Contract:** TRUST9-058 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/personal_money.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use Common Money exact representations and approved conversion policy; formatting/rounding independent.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FinanceCurrencyMissing prevents qualified amount. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-058-A1

Number without currency cannot use an unrelated Book default. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Personal money

### Ownership

This file owns Personal money evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Require exact Book and economic subject scope for saved goals and no implicit sharing. Identical names and target values in different Books remain separate.

### Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Personal money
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

**Proposed; NotRun.** Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name. Additional module case: Replay unchanged list_goals response at original scoped cut and compare strengthened qualification independently. Reuse a reference in a separate Book and verify disclosure stays within the original authorized scope. Expected: Require exact Book and economic subject scope for saved goals and no implicit sharing. Identical names and target values in different Books remain separate.
