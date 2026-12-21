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


---

## Candidate 111: planned canonical flat-root migration design

# Ownership

This file owns the planned `src/ageing/mod.rs` responsibility in the [Accounting design](../ACCOUNTING-DESIGN.md). Return a reproducible ageing view from one cutoff, policy revision and qualified open-item revision.

The Rust file is not present at the pinned baseline. [Current aged_payables.rs](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/aged_payables.rs): The route requests up to 5,000 bill and disbursement records each and uses the newest readable bill or payment date when no cutoff was supplied.

Future planned module rust/crates/domains/accounting/src/ageing/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 1014.

# Does not own

This file does not own authoritative ledger posting, receipts, exact-money primitives, domain evidence origination, policy publication, external payments, or user authorization.

# Invariants

Return a reproducible ageing view from one cutoff, policy revision and qualified open-item revision. Inputs carry the relevant `ItemId, DueDate, AsOf, BucketPolicyRevision, Money` in an authorized Book scope. Evaluate scope and the exact source revision before changing local workflow state. Expose qualified output and unresolved evidence separately. Preserve existing route and source IDs through cutover.

Reconciliation rule: An ageing projection is read-only and binds exact item cut, due-date evidence and bucket edition; independent currency groups remain distinct. Exact direct child designs: `aggregation.rs.md`, `buckets.rs.md`, `calculation.rs.md`, `configuration.rs.md`, `due_dates.rs.md`.

# Integration

```text
Trade open-item feed
   ↓
Accounting ageing/mod
   ↓
AgeingView
```

For a posting path, prepare or recover the original Ledger Services effect. Read-only paths never submit effects.

# Scalability

No semantic limit is imposed on in-scope history. Stream or page on a stable evidence cut using configurable resource budgets; a partial or truncated population is never complete.

# Determinism

Use supplied cutoff and policy revision with stable scoped identities for ordering and replay. Reject alias collisions and ambiguous evidence instead of resolving them by input order.

# Resource safety

Use safe Rust, bounded per-page state and resumable cursors. Preserve durable checkpoints and reconcile ambiguous submit results by original identity before any retry.

# Errors

Distinguish: Unqualified due date or inconsistent cutoff. Reject invalid or unauthorized inputs before side effects; classify missing evidence as pending rather than false or zero. Do not report an unknown commit as rejected.

# Serialization

Version the applicable `ItemId, DueDate, AsOf, BucketPolicyRevision, Money` envelope; use Common exact-money encoding and explicit currency on every amount. Preserve absent, unknown and zero separately and maintain existing wire keys until an approved compatibility migration.

# Testing

File-specific proposed acceptance (NotRun): Two synthetic due dates at cutoff and day after route once per item, preserve unknown date separately and retain named cutoff and currency groups.

Run [ACC105-01](../ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md#acc105-01) plus a module-specific test for the following rule: Return a reproducible ageing view from one cutoff, policy revision and qualified open-item revision. Assert the affected records and evidence links, not just totals. New behavior remains NotRun.
