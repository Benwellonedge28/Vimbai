# Ownership

This file owns acceptance for 408 new Classification file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication.

# Invariants

[Accounting chart construction](../../domains/accounting/src/chart.rs) is existing specialized semantic behavior. Common Classification supplies typed taxonomy, crosswalk and version references. It cannot choose an account or replace the Accounting chart authority.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Classification qualification and recovery
   ↓
authorized catalogue and semantic owners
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

L02: keep unweighted one-to-many classification unresolved without double-counting amounts.

Pinned owner: `rust/crates/common/classification/CLASSIFICATION-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## L01

**NotRun.** Two schemes use code 100. Lookup without requested scheme cannot return one silently; both original codes remain available under their scopes.

## L02

**NotRun.** One source maps to two targets without allocation weights. Keep an unresolved mapping and do not duplicate its amount in target rollups.

## L03

**NotRun.** After a local rename, historic reports continue using the old approved edition; another tenant still sees unchanged canonical terms.

## L04

**NotRun.** A valid formatted code belongs to an unverified source edition. Preserve evidence reference but refuse classification qualification.
