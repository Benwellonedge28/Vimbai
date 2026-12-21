# Ownership

This file owns acceptance for 399 new Data file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation.

# Invariants

[Legacy warehouse query](src/warehouse.rs) records an empty results list without aggregating business rows. [Legacy restore](src/backup.rs) records completed metadata without proving an isolated restore. Preserve both legacy responses, never equate them with executed query or verified archive recovery.

- `src/backup/mod.rs` (planned; not in the current draft) overlaps [backup.rs](src/backup.rs). Keep legacy flat source active until a single compatibility-tested root move is qualified.
- `src/pipelines/mod.rs` (planned; not in the current draft) overlaps [pipelines.rs](src/pipelines.rs). Keep legacy flat source active until a single compatibility-tested root move is qualified.
- `src/warehouse/mod.rs` (planned; not in the current draft) overlaps [warehouse.rs](src/warehouse.rs). Keep legacy flat source active until a single compatibility-tested root move is qualified.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Data qualification and recovery
   ↓
qualified restart, review and financial owners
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

D02 requires execution evidence before an empty result can qualify. D03 rejects an incorrect tenant link even when independent source and target totals are equal. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## D01

**NotRun.** Two scopes use same dataset label; migration preserves independent stable IDs and rejects accidental cross-link.

## D02

**NotRun.** A legacy empty response without query execution evidence is not a verified zero total; approved query with an empty result reports no rows explicitly.

## D03

**NotRun.** Manifest totals match but one record refers to wrong tenant. Block cutover even when checksums verify; original data remains unchanged.

## D04

**NotRun.** A recipient is revoked after report generation; export and cached metadata are withheld while minimum authorized audit remains available.
