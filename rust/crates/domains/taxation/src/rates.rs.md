# rates.rs design contract

**Contract:** TRUST6-106 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/rates.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve qualified table revision by jurisdiction, category and effective cut, preserving source and exact rate.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TaxRateUnknown refuses unsupported comparison or default. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-106-A1

Shared category name across jurisdictions uses independent approved rates, not generic fallback. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Overlapping tax rate windows

### Ownership

This file owns eligibility and ambiguity of registered rate editions.

### Does not own

This file does not own jurisdiction assignment, release approval, filing or posting.

### Invariants

Legacy applicable uses first stored match with an inclusive end and preserves its fallback separately. Qualified selection collects every approved active edition for the same regime/category/scope covering the event date. Only explicit published supersession or precedence can reduce competing candidates; incomplete scan or unresolved overlap returns no qualified rate. A valid zero rate remains distinct from unknown.

### Integration

~~~text
Scoped tax intent and complete effective-edition table
   ↓
Overlapping tax rate windows
   ↓
Assessment and variance readers
~~~

### Scalability

Page with a stable table revision and completeness marker, not a per-request row cap.

### Determinism

Event date, jurisdiction, precedence edition and ordered eligible revision IDs fix the result.

### Resource safety

Use exact decimal rates and checked date parsing; return no unqualified rate on stale source data.

### Errors

AmbiguousRate, RateWindowInvalid, UnknownRate.

### Serialization

Regime/category IDs, jurisdiction, date bounds, rule revision, exact rate and typed disposition.

### Testing

**Proposed; NotRun.** On a shared boundary day two approved rates cover the same regime; without precedence stop and list both eligible editions for authorized review. Reverse storage ordering; result unchanged.
