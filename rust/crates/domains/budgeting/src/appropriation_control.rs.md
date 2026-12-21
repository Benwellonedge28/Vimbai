# appropriation_control.rs design contract

**Contract:** TRUST7-063 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/appropriation_control.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Check exact available scope and qualified budget cut before returning advisory or authorized decision evidence.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AppropriationLimitExceeded has no effects. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-063-A1

Request one minor unit over available and observe no accepted change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Spend consumes only its eligible reservation

### Ownership

This file owns conditional appropriation reservation and qualified spend projection.

### Does not own

This file does not own funds movement, Accounting recognition, or universal policy approval.

### Invariants

Legacy transact can drive committed below zero and stores its compatibility behavior. Qualified amount consumption names the exact reservation and current appropriation edition, rejects over-consumption, preserves approved less committed less spent, and uses original effect identity so concurrent reserved capacity is never counted twice.

### Integration

~~~text
Approved appropriation and scoped reservation/spend evidence
   ↓
Spend consumes only its eligible reservation
   ↓
Budget authority views and Accounting intake
~~~

### Scalability

Compute capacity over stable scoped reservation and spend inventory, not recent displayed rows.

### Determinism

Pin cutoff, appropriation/reservation revisions and exact Money; concurrent requests require conditional admission.

### Resource safety

Unknown response recovers original receipt; do not reissue movements or post journals here.

### Errors

ReservationInsufficient, CapacityConflict, EffectUnknown.

### Serialization

Appropriation and reservation IDs, exact approved/committed/spent amounts, receipt and cutoff.

### Testing

**Proposed; NotRun.** USD 100 approved, USD 70 reserved, USD 30 spent from it gives committed 40/spent 30/available 30. New USD 40 request fails; replay does not consume again.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the appropriation control module surface contract for Budgeting `appropriation_control`. The planned target `src/appropriation_control/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 1206.

The future planned module rust/crates/domains/budgeting/src/appropriation_control/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 1206.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Expose declared child interfaces: `appropriation.rs`, `appropriation_authority.rs`, `appropriation_currency.rs`, `appropriation_definition.rs`, `appropriation_period.rs`, `appropriation_registry.rs`, `appropriation_scope.rs`, `appropriation_status.rs`, `balances/`, `controls/`, `history/`, `operations/`. Importing them does not authorize a mutation. Keep the [existing flat module](appropriation_control.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Retain supplied appropriation identity, period edition and observed review/outcome metadata as separate records. The existing flat source and compatibility surface remain authoritative until separately qualified migration; a proposal cannot imply a recognized appropriation or available funds. Direct child designs (not source): [appropriation.rs.md](appropriation_control/appropriation.rs.md), [appropriation_authority.rs.md](appropriation_control/appropriation_authority.rs.md), [appropriation_currency.rs.md](appropriation_control/appropriation_currency.rs.md), [appropriation_definition.rs.md](appropriation_control/appropriation_definition.rs.md), [appropriation_period.rs.md](appropriation_control/appropriation_period.rs.md), [appropriation_registry.rs.md](appropriation_control/appropriation_registry.rs.md), [appropriation_scope.rs.md](appropriation_control/appropriation_scope.rs.md), [appropriation_status.rs.md](appropriation_control/appropriation_status.rs.md), [mod.rs.md](appropriation_control/balances/mod.rs.md), [mod.rs.md](appropriation_control/controls/mod.rs.md), [mod.rs.md](appropriation_control/history/mod.rs.md), [mod.rs.md](appropriation_control/operations/mod.rs.md).

# Integration

```text
approved plan or qualified authority and original operation
   ↓
appropriation control module surface
   ↓
Budgeting durable quantitative controls
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible appropriation control module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy record A1 period P2 has review reference R3 and no commitment receipt; archived and future descriptor views preserve A1/P2/R3, status unresolved and no financial effects. Independently compare caller-facing import names and response fields under both fixture routes.


Apply [C](../BUDGETING-ACCEPTANCE-154.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
