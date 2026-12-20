# investment_property.rs design contract

**Contract:** TRUST8-045 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/investment_property.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track property status and source rights; require approved valuation method and exact date before proposing recognized revaluation.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvestmentPropertyQuoteStale refuses unrelated valuation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-045-A1

Valuation for other property or date cannot be applied based on matching value. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Do not certify modeled property proceeds as actual

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8fb13aae9844418d0d52bcb3cf30516f2ce81cfd`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets analysis

**Typed input and preconditions:** PropertyId, model revision, observation basis and independent receipt; pinned legacy analysis uses fixed illustrative inputs and cost-based disposal model..

**Required result:** Retain modeled output as Forecast/Illustration and append separately verified actual disposition when eligible.

**Failure/no-effect boundary:** No provider cash, title transfer or journal inferred from a model.

**Acceptance cases (NotRun):**

- B114-23-A: Cost-based multiplier example remains forecast.
- B114-23-B: Qualified observed disposal creates separate historical result without overwriting model run.


## Reconciled implementation contract: Current property measurement evidence

### Ownership

This file owns Current property measurement evidence as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned fair-value projection carries forward the last reporting measurement when the current value key is absent. Preserve the legacy display but qualify a current result only with the exact property and measurement edition; a carry-forward can never certify a zero change.

### Integration

~~~text
Assets owner evidence
   ↓
Current property measurement evidence
   ↓
Current property measurement evidence consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** An opening USD100 with missing current measurement stays USD100 in legacy display with no reported gain; qualified projection is incomplete. An independently supplied current USD100 yields verified zero change in the projection, not a posted journal.
