# Ownership

This file owns acceptance for 407 new Tenancy file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol.

# Invariants

[Current tenancy resolver](src/access.rs) actually retains the ordinary Book-membership fallback for attached Books; keep explicit legacy compatibility. Security administration and protected ledger operations require the applicable organisation-backed authority. Never resolve this difference by silently revising a historical membership row.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Tenancy qualification and recovery
   ↓
authorized compatibility and recovery consumers
```

Implement scoped types and owner receipts first; then implement verified resume, compatibility projections, separate authority activation and staged cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. Do not use live device data, protected keys or actual deliveries.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

T01: movement after a closed period preserves historical hierarchy while current membership governs future access.

Pinned owner: `rust/crates/platform/tenancy/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## T01

**NotRun.** Move a unit after close of reporting period. Historical reports retain the old parent; fresh membership is checked before new access.

## T02

**NotRun.** A revoked organisation member has a legacy active Book row. Preserve ordinary legacy behavior, but deny protected ledger access and ensure opening a link alone never activates a membership.

## T03

**NotRun.** Two tenants have identical Book and user labels; a cross-tenant query is denied without revealing protected titles or existence.

## T04

**NotRun.** After a lost revision reply, original ID lookup returns the applied lifecycle revision once. A snapshot with swapped memberships is blocked even if row totals agree.

## T05

**NotRun.** One queued membership event precedes revocation; recipient checks are repeated at delivery, and the message cannot authorize protected activity.
