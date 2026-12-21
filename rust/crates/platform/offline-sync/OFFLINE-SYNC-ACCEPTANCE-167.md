# Ownership

This file owns acceptance for 680 new Offline Sync file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Book profile selection, identity or grant issuance, security primitives, accounting, ledger posting or durable transaction implementation.

# Invariants

[Legacy sync](src/sync.rs) stores opaque entries and skips already-held entry IDs. Acceptance of a batch does not prove owner application. Keep that legacy transport response; the qualified path uses original IDs and explicit owner evidence to report a state beyond sync storage.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Offline Sync qualification and recovery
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

Observe queued draft, transport completion and owner application independently. Resume a partial transfer at its exact offset; do not promote pending work after revocation or infer a durable effect from completion. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## S01

**NotRun.** An older peer understands transport but not protected operation outcomes. Preserve drafts and refuse promotion to posted; ordinary compatibility stays explicitly labeled.

## S02

**NotRun.** An offline device was revoked while disconnected. Its queued draft remains locally pending, and reconnection cannot obtain a protected commit or disclose newly restricted entries.

## S03

**NotRun.** Lose the reply after durable owner application. Lookup yields the same original result; a second submission is not applied and the replica does not infer posting from transport ACK.

## S04

**NotRun.** Drop transport after two of three chunks; resume only the missing range. No operation is applied from the partial stream.

## S05

**NotRun.** Two offline edits use the same base and conflicting values. Preserve both pending candidates and keep the protected owner result unchanged until explicit resolution.

## S06

**NotRun.** A snapshot passes byte verification but its target Book membership is revoked. Keep isolated restored data and generate no writer activation or sync effect.
