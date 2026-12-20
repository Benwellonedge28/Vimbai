# fixed_assets.rs design contract

**Contract:** TRUST8-040 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/fixed_assets.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track stable asset life state and exact owner record. Maintenance condition and depreciation eligibility do not activate, transfer or dispose by themselves.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AssetLifecycleConflict blocks unsupported transition. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-040-A1

Maintenance mark completed does not change asset ownership or disposal status. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Disclose incomplete schedule and estimate assumptions

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `24461c96367c5bdbf3e04c5a68dc5b119ccdb51d`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets analysis, not procurement

**Typed input and preconditions:** BookScope, AssetRegisterCut and AnalysisProfile; pinned analysis summary covers register but schedule first ten and replacement estimate assumptions..

**Required result:** Preserve compatibility; qualified view marks scoped coverage and modeled amounts separately from acquired assets.

**Failure/no-effect boundary:** Estimate is not procurement decision, physical condition or replacement receipt.

**Acceptance cases (NotRun):**

- B114-17-A: 11-asset fixture keeps 11 in summary, with 10 legacy-schedule entries explicitly labeled partial.
- B114-17-B: Unknown/zero qualified basis does not infer zero procurement need.


## Reconciled implementation contract: Fixed-asset schedule coverage

### Ownership

This file owns Fixed-asset schedule coverage as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy schedule deliberately limits displayed rows via SCHEDULE_CAP. Keep the existing display but mark it partial, and qualify full reporting only from an authorized pinned complete stream.

### Integration

~~~text
Assets owner evidence
   ↓
Fixed-asset schedule coverage
   ↓
Fixed-asset schedule coverage consumer with a pinned Book scope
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

**Proposed; NotRun.** Eleven assets produce ten legacy schedule rows; full report must account for eleven IDs or remain partial. Asset at residual is not sold, retired or posted.
