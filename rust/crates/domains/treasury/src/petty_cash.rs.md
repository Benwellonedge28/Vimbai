# petty_cash.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Petty cash funds, what went in and out, and what they hold.

| Rule | Where it is tested |
| --- | --- |
| A fund holds what all its transactions left in it, not only the newest 2,000 of the Book | `a_fund_holds_what_its_every_transaction_left_in_it` |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| Limits, balances and vouchers are in the money the Book keeps now | `petty_cash_and_appropriations_carry_on_in_the_new_money` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| A change of a fund sends only what changes. Until 2026-12-27 it sent the owner of the record along, which the store refuses, so no fund could be changed | `petty_cash_and_appropriations_carry_on_in_the_new_money` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST9-104 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/petty_cash.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Reconcile exact observed fund balances and approved vouchers at one cut, recording discrepancy separately.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PettyCashCountMismatch never synthesizes balancing receipt. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-104-A1

Expected 100 and observed 98 retains explicit discrepancy 2. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Petty cash

### Ownership

This file owns Petty cash evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Separate expected ledger balance, witnessed count and previously observed voucher records; a local voucher label does not move or prove cash.

### Integration

~~~text
Qualified cash/risk observations and dated assumptions
   ↓
Petty cash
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

**Proposed; NotRun.** USD 100 available, EUR 100 restricted and USD 50 expected remain distinct. A pooled total or an internal status marked completed cannot report funds transferred or available. Additional module case: Replay unchanged list_transactions response at original scoped cut and compare strengthened qualification independently. Retain verified USD100, restricted EUR100 and expected USD50 in separate roles. Expected: Separate expected ledger balance, witnessed count and previously observed voucher records; a local voucher label does not move or prove cash.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/petty_cash.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/treasury/TREASURY-DESIGN.md` line 329; direct owner-local child documentation verified: funds/mod.rs, transactions/mod.rs, vouchers/mod.rs, controls/mod.rs. The migration is blocked until source, consumers and acceptance pass independently.

Petty cash root preserves fund, transaction, voucher and control metadata and differentiates custody evidence from recorded request.

Proposed acceptance (NotRun): Two fund rows share label, one has restriction descriptor; voucher V points to only the restricted fund. Reader maintains distinct funds and voucher reference without moving or approving cash.

Named existing case: `rust/crates/domains/treasury/TREASURY-ACCEPTANCE-157.md#l` (NotRun).

### Ownership

This file owns the petty cash module surface contract for Treasury `petty_cash`. The planned target `src/petty_cash/mod.rs` appears in the [pinned master](../TREASURY-DESIGN.md) at source line 329.

### Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

### Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `controls/`, `funds/`, `transactions/`, `vouchers/`. Import is inert and cannot approve or move money. Keep the [existing flat module](petty_cash.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
qualified Banking balances and internal position evidence
   ↓
petty cash module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

### Scalability

No semantic limit is imposed on eligible petty cash module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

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
