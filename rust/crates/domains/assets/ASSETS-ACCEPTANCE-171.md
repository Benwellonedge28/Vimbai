# Ownership

This file owns acceptance for 430 new Assets file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

# Invariants

[Legacy depreciation](src/depreciation.rs) preserves different supported calculator behaviors, including the batch declining-balance convention. Maintain these compatibility outputs; qualified schedules require explicitly approved method and residual basis, and no schedule can prove disposal, proceeds or posting.

- `rust/crates/domains/assets/src/amortization/mod.rs.md` (planned; not present at the pinned draft head) overlaps [amortization.rs](src/amortization.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/assets/src/depreciation/mod.rs.md` (planned; not present at the pinned draft head) overlaps [depreciation.rs](src/depreciation.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/assets/src/fixed_assets/mod.rs.md` (planned; not present at the pinned draft head) overlaps [fixed_assets.rs](src/fixed_assets.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/assets/src/goodwill/mod.rs.md` (planned; not present at the pinned draft head) overlaps [goodwill.rs](src/goodwill.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/assets/src/intangible_assets/mod.rs.md` (planned; not present at the pinned draft head) overlaps [intangible_assets.rs](src/intangible_assets.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/assets/src/inventory/mod.rs.md` (planned; not present at the pinned draft head) overlaps [inventory.rs](../../calculations/performance_measures/src/inventory.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/assets/src/investment_property/mod.rs.md` (planned; not present at the pinned draft head) overlaps [investment_property.rs](src/investment_property.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.
- `rust/crates/domains/assets/src/revaluation/mod.rs.md` (planned; not present at the pinned draft head) overlaps [revaluation.rs](src/revaluation.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Assets qualification and recovery
   ↓
authorized risk, asset, register and Accounting consumers
```

Implement scoped types and owner receipts first; then implement verified resume, compatibility projections, separate authority activation and staged cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live provider contacts, unrelated disclosures or modification of authoritative financial data.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

A02: USD100 residual after USD1,000 original cost does not imply retirement or posting.

Pinned owner: `rust/crates/domains/assets/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## A01

**NotRun.** A leased asset and an owned asset share serial display text. Keep separate ownership and use records; no acquisition or asset transfer is inferred.

## A02

**NotRun.** USD1,000 cost and USD100 residual reach the scheduled USD100 value without retiring the asset or posting anything until separately authorized.

## A03

**NotRun.** An asset is retired and a USD300 quote exists, but no receipt or Accounting decision; mark retired while settlement and derecognition remain unconfirmed.

## A04

**NotRun.** A physically accepted asset and matching journal text have no durable receipt. It appears in the asset register, not as a confirmed posting.

## A05

**NotRun.** A migration swaps two components of identical value. Block activation; resuming a previously committed asset change by original ID returns one effect.
