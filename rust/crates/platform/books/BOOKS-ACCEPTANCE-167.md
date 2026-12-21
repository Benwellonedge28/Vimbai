# Ownership

This file owns acceptance for 443 new Books file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport.

# Invariants

Books is design-only at this commit. The [legacy Sync Book implementation](../offline-sync/src/sync.rs) accepts five wire tiers and must remain available for its existing clients. Introduce six versioned launch profiles behind the same Book identity; do not infer ambiguous mappings, delete legacy Nonprofit, or treat a layout change as a financial migration.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Books qualification and recovery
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

Reconcile the six designed profiles against legacy wire identities by pinned conversion rules. Keep ambiguous legacy Business unresolved and retain legacy Nonprofit. Compare Book identifiers, aliases and ledger history before and after a profile-only change. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

The owner path is design-only at the verified draft head; no crate build or feature implementation is asserted.

## B01

**NotRun.** Create fixtures for all six launch profiles. Keep Hustle separate from Sole Trader; legacy Business with ambiguous intent stays unresolved, and legacy Nonprofit is preserved instead of relabelled.

## B02

**NotRun.** A Hustle Book changes profile for the same owner and retains its history; a new Company gets a separate Book and no automatic transfer of assets, debts or membership.

## B03

**NotRun.** An archive metadata match with incomplete package bytes is refused without partial import or granting access.

## B04

**NotRun.** Restore yesterday's Book to a new device after access was revoked. The restore grants no write authority and the archive does not reactivate sync or posting.

## B05

**NotRun.** Equal Book counts but crossed owner IDs fail cutover; test all six launch profiles and unmapped legacy tiers without deleting historical records.
