# cash_optimization.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| The balance, the minimum and the interest rate of a cash account are read exactly, as text or as a number, and one that cannot be read is refused | `a_minimum_and_a_rate_sent_as_text_are_kept_and_unreadable_ones_refused` |

**Contract:** TRUST9-099 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/cash_optimization.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Generate advisory scenarios using explicit floor, eligible positions and qualified forecasts; no movement initiation.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CashOptimizationInfeasible never chooses least invalid option. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-099-A1

All projected alternatives below required floor produce no eligible recommendation. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Cash optimization

### Ownership

This file owns Cash optimization evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Legacy suggestions are advisory only; potential USD20 reserve change never becomes verified current cash or an instruction.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Cash optimization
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

**Proposed; NotRun.** A USD 20 expected inflow does not increase qualified current cash. A model may forecast the additional USD 20 while maintaining observation and confidence evidence separately. Additional module case: Replay unchanged suggestions response at original scoped cut and compare strengthened qualification independently. Projected USD20 must not become current available funds. Expected: Legacy suggestions are advisory only; potential USD20 reserve change never becomes verified current cash or an instruction.


## Candidate 116: future owner-local module boundary (design-only; NotRun)

The live flat source `src/cash_optimization.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 470; direct owner-local child documentation verified: optimization_request.rs, optimization_objective.rs, optimization_constraints.rs, surplus_cash.rs, idle_cash.rs, cash_shortfall.rs, account_yield_reference.rs, cash_allocation.rs, reserve_top_up.rs, cash_sweep_proposal.rs, optimization_result.rs, recommendation.rs, recommendation_history.rs, recommendation_validation.rs. The migration is blocked until source, consumers and acceptance pass independently.

Retain independent input snapshot, constraints, candidate allocation, recommendation and approval evidence. Neither a suggested reserve top-up nor a positive projected cash yield is an executed movement.

Proposed acceptance (NotRun): A synthetic surplus recommendation cites USD 30 from snapshot A. Snapshot B has USD 0 available; retain original recommendation as stale, do not execute or claim funds moved.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#l` (NotRun).

### Ownership

This file owns the cash optimization module surface contract for Treasury `cash_optimization`. The planned target `src/cash_optimization/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 470.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `account_yield_reference.rs`, `cash_allocation.rs`, `cash_shortfall.rs`, `cash_sweep_proposal.rs`, `idle_cash.rs`, `optimization_constraints.rs`, `optimization_objective.rs`, `optimization_request.rs`, `optimization_result.rs`, `recommendation.rs`, `recommendation_history.rs`, `recommendation_validation.rs`, `reserve_top_up.rs`, `surplus_cash.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](cash_optimization.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified Banking balances and internal position evidence
   ↓
cash optimization module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible cash optimization module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [L](../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
