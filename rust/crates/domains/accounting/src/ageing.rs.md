# ageing.rs design contract

**Contract:** TRUST7-033 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/ageing.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Define versioned date rules against explicit as-of and validated disjoint intervals.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvalidAgeingBands refuses overlaps. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-033-A1

Adjacent boundaries assign each invoice exactly once. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Pin original due date and rule version

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `82d502fa6899e2e6645a6b677322f131e90ca148`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Shared aging rules; statement owner read-only

**Typed input and preconditions:** AsOfLocalDate, original and effective due date, scheme/version and reason; pinned common rules for both AP and AR..

**Required result:** Return exact eligibility and explicit inference when no original due date. Preserve old statement revisions under prior policy.

**Failure/no-effect boundary:** Dates/terms never imply funds receipt or generate reminders automatically.

**Acceptance cases (NotRun):**

- B114-12-A: Due date equal to as-of is not overdue.
- B114-12-B: New band policy changes only new report, never previous snapshot.


## Ageing with explicitly undated obligations

### Ownership

This file owns one boundary rule for current, overdue and undated Accounting balances.

### Does not own

This file does not own issuing bills, altering contractual due dates or applying payments.

### Invariants

Keep the existing inclusive bucket boundaries and shared payables/receivables helper. A qualified view uses authoritative due-date evidence and an explicit as-of calendar day. Missing or invalid dates are separately counted and never mapped to Current. An approved due-date correction becomes a new view revision; preserve the prior snapshot.

### Integration

~~~text
Qualified open obligations and due-date evidence
   ↓
Ageing with explicitly undated obligations
   ↓
Payables, receivables and statement readers
~~~

### Scalability

Page the population at one cutoff, including unresolved-date count and exact currency-segregated totals.

### Determinism

Use scoped obligation identity and calendar-policy revision; due today means current, days 30 and 31 are distinct.

### Resource safety

Use exact Money and validated dates; do not coalesce empty or unmapped dates to today.

### Errors

DueDateUnknown, InvalidDate, AgeingCutIncomplete.

### Serialization

Obligation ID, as-of day, due-date revision, band or undated reason, currency and balance.

### Testing

**Proposed; NotRun.** Jan 31 obligation is Current on Jan 31 and first overdue band Feb 1. An invalid date stays Undated without suppressing its balance.
