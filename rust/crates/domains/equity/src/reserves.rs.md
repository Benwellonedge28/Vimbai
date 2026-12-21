# reserves.rs design contract

**Contract:** TRUST8-074 · **Owner lane:** Equity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/reserves.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Classify exact reserve scope and approved effective transfer policy; separate interim plan and confirmed journal facts.

## Boundary and compatibility

Equity owns holding and corporate action facts. It cannot issue tenancy membership, legal permission or financial settlement proofs. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

EquityReservePolicyConflict blocks unapproved transfer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-074-A1

Restricted-to-unrestricted plan without release proof yields no committed-equity effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Reserves

### Ownership

This file owns Reserves evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Read original reserve category, posting evidence and caller scope at the requested cut; approval or a reserve delta alone does not certify payment.

### Integration

~~~text
Scope-qualified share facts, register revisions and independent receipt evidence
   ↓
Reserves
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

**Proposed; NotRun.** A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. Additional module case: Replay unchanged reserve_history response at original scoped cut and compare strengthened qualification independently. Keep report generation separate from settlement and accounting evidence. Expected: Read original reserve category, posting evidence and caller scope at the requested cut; approval or a reserve delta alone does not certify payment.


## Candidate 122: future owner-local module boundary (design-only; NotRun)

The live flat source `src/reserves.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/equity/EQUITY-DESIGN.md` line 725; direct owner-local child documentation verified: reserve_definition.rs, registry.rs, reserve_classification.rs, reserve_position.rs, restrictions.rs, general/mod.rs, statutory/mod.rs, redemption/mod.rs, restricted/mod.rs, other_equity_components/mod.rs, movements/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Reserve catalogue distinguishes source classification, movement, restriction and independently recorded balance descriptors; a reserve name or reviewed amount does not evidence available cash.

Proposed acceptance (NotRun): Two mock reserve descriptors carry equal balances but differing original reserve and restriction IDs; view preserves both, and a supplied allocation record without settlement evidence remains unqualified, without payout or journal.

Named existing case: `rust/crates/domains/equity/EQUITY-ACCEPTANCE-171.md#e03` (NotRun).

### Ownership

This file owns the reserves module surface contract for Equity `reserves`. The planned target `src/reserves/mod.rs` appears in the [pinned master](../EQUITY-DESIGN.md) at source line 725.

### Does not own

This file does not own legal rulings, Book grants, payment execution, Accounting recognition, ledger posting or custody.

### Invariants

Declare, allocate, approve, settle and post separately. Approved reserve classification does not prove available cash and computed payout is not a payment instruction. Expose the mapped local interfaces: `general/`, `movements/`, `other_equity_components/`, `redemption/`, `registry.rs`, `reserve_classification.rs`, `reserve_definition.rs`, `reserve_position.rs`, `restricted/`, `restrictions.rs`, `statutory/`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](reserves.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
approved distribution decision and independent supporting balances
   ↓
reserves module surface
   ↓
classification and settlement reconciliation
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible reserves module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `SettlementUnverified`, `ReserveBasisMissing`, `DistributionBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `distribution_id`, `approval_edition`, `entitlement_cutoff`, `exact_money`, `settlement_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [E03](../EQUITY-ACCEPTANCE-171.md#e03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
