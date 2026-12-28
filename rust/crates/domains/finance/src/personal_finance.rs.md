# personal_finance.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The months left of a debt count the interest still to come. A payment that never pays it off has no such number | `the_months_left_count_the_interest_that_is_still_to_come` |
| A debt's monthly payment is worked out in decimals and rounded once, at the cent | `the_scheduled_payment_is_the_level_payment_over_the_term` |
| A debt, payment or investment with an amount that cannot be read is an error | Not tested in this file; `amount_on` itself is tested in the database part |

**Contract:** TRUST9-057 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/personal_finance.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Build scoped exact observed and projected views with separate stock and service ratios.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PersonalFinanceCoverageIncomplete retains unknown inputs. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-057-A1

Stale liability feed cannot make household appear debt-free. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Personal finance

### Ownership

This file owns Personal finance evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

List authorized recurring records as planned occurrences, not completed receipt. USD50 expected against USD60 verified uncommitted cannot display as USD110 available.

### Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Personal finance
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

**Proposed; NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110. Additional module case: Replay unchanged list_recurring response at original scoped cut and compare strengthened qualification independently. Put USD50 forecast beside USD100 verified and USD40 committed; verify USD60 current eligible and conditional evidence separate. Expected: List authorized recurring records as planned occurrences, not completed receipt. USD50 expected against USD60 verified uncommitted cannot display as USD110 available.
