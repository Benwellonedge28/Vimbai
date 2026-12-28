# personal_dates.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A bill of the 31st is due on the 31st again after February | `a_bill_of_the_31st_is_due_on_the_31st_again_after_february` |
| Each frequency moves by its own step, and an old item is counted from the day it is due | `each_frequency_moves_by_its_own_step` |
| A day that does not exist is no date | `a_day_that_does_not_exist_is_no_date` |

**Contract:** TRUST9-056 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/src/personal_dates.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use explicit scoped calendar and date conventions, not process time or implicit timezone.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FinanceDateBasisAmbiguous refuses qualification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-056-A1

A date-only deadline remains the same calendar day in a second timezone. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Personal dates

### Ownership

This file owns Personal dates evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Keep original calendar/frequency context and legacy recurrence behavior; late or corrected event dates must not rewrite the captured original occurrence identifier.

### Integration

~~~text
Scoped plan and qualified source assumptions
   ↓
Personal dates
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

**Proposed; NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate. Additional module case: Replay unchanged advance response at original scoped cut and compare strengthened qualification independently. Advance current revision after capturing original evidence, then resolve original identity without reapplying. Expected: Keep original calendar/frequency context and legacy recurrence behavior; late or corrected event dates must not rewrite the captured original occurrence identifier.
