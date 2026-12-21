# treasury_management.rs design contract

**Contract:** TRUST9-108 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_management.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track immutable proposal, scope, approvals, dependencies and owner result identity.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TreasuryDecisionOutcomeUnknown resolves original attempt only. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-108-A1

Lost reply does not permit new transfer request. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Treasury management

### Ownership

This file owns Treasury management evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Track expected timing and source coverage once; disclosed USD20 projected does not change verified on-hand cash.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Treasury management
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

**Proposed; NotRun.** A USD 20 expected inflow does not increase qualified current cash. A model may forecast the additional USD 20 while maintaining observation and confidence evidence separately. Additional module case: Replay unchanged cash_forecast response at original scoped cut and compare strengthened qualification independently. Projected USD20 must not become current available funds. Expected: Track expected timing and source coverage once; disclosed USD20 projected does not change verified on-hand cash.


## Candidate 116: future owner-local module boundary (design-only; NotRun)

The live flat source `src/treasury_management.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 687; direct owner-local child documentation verified: treasury_workspace.rs, treasury_operating_model.rs, treasury_objectives.rs, treasury_plan.rs, daily_treasury_position.rs, cash_burn.rs, cash_runway.rs, treasury_decision.rs, decision_approval_reference.rs, treasury_operation_history.rs. The migration is blocked until source, consumers and acceptance pass independently.

Operating plans, objectives, internal decisions and independently accepted owner evidence remain distinct, preserving original workspace and edition.

Proposed acceptance (NotRun): Plan edition 1 proposes USD 20 cash reserve and edition 2 supersedes budget assumptions; no owner receipt exists, so do not change confirmed reserves.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#s` (NotRun).

### Ownership

This file owns the treasury management module surface contract for Treasury `treasury_management`. The planned target `src/treasury_management/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 687.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Governed limits and reports apply to authorized evidence; keep observed, projected and received separate. Reviewed report or policy trigger does not execute external actions or establish conformance. Limit disclosure to current scope. Expose declared child interfaces: `cash_burn.rs`, `cash_runway.rs`, `daily_treasury_position.rs`, `decision_approval_reference.rs`, `treasury_decision.rs`, `treasury_objectives.rs`, `treasury_operating_model.rs`, `treasury_operation_history.rs`, `treasury_plan.rs`, `treasury_workspace.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](treasury_management.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified operator policy, owner evidence and scoped snapshots
   ↓
treasury management module surface
   ↓
approved treasury control and reports
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible treasury management module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `PolicyUnqualified`, `CoverageMissing`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `PolicyId`, `Edition`, `Scope`, `Cutoff`, `Snapshot`, `AuthorityRef`, `Completeness`, `PublicationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [S](../TREASURY-ACCEPTANCE-157.md#s) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
