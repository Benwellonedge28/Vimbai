# cash_management.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Cash accounts, transfers between them, and liquidity.

| Rule | Where it is tested |
| --- | --- |
| Every account is found and counted | Not tested in this file; the reading itself is tested in the database part |

**Batch 070 implementation handoff reconciliation.** Preserve legacy internal projections using one amount and completed status; do not call them as observational cross-currency matching or external execution. See [operation contracts](../../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST9-098 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/cash_management.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Report approved cut and separate pending, restricted, reserved and available totals without duplicate attribution.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CashAvailabilityUnknown keeps affected values unresolved. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-098-A1

One reserved and one restricted claim on same funds cannot both deduct blindly. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Cash management

### Ownership

This file owns Cash management evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Preserve local account labels and historical response while available, restricted, and forecasted roles require independent source evidence.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Cash management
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Additional module case: Replay unchanged list_accounts response at original scoped cut and compare strengthened qualification independently. Retain verified USD100, restricted EUR100 and expected USD50 in separate roles. Expected: Preserve local account labels and historical response while available, restricted, and forecasted roles require independent source evidence.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/cash_management.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 276; direct owner-local child documentation verified: accounts/mod.rs, balances/mod.rs, movements/mod.rs, transfers/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

The cash management root remains a catalogue of source account references, balance edition, movements and transfer record metadata; no observed record qualifies as external settlement without separate owning evidence.

Proposed acceptance (NotRun): Mock account A and B share name; transfer T has draft status with independent observation tied to U. Root reader retains A and B by original ID and reports T as draft, without new settlement or owner mutation.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#l` (NotRun).

### Ownership

This file owns the cash management module surface contract for Treasury `cash_management`. The planned target `src/cash_management/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 276.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `accounts/`, `balances/`, `movements/`, `transfers/`. Import is inert and cannot approve or move money. Keep the [existing flat module](cash_management.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified Banking balances and internal position evidence
   ↓
cash management module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible cash management module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
