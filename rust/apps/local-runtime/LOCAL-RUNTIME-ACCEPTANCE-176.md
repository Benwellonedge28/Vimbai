# Ownership

This file owns acceptance for 695 new Local Runtime file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Book authority, domain effects, Accounting recognition, posting, cryptographic primitives or arbitrary remote execution.

# Invariants

[Local Runtime composition](src/main.rs) uses the existing engine routes and profile mounts. Keep existing supported profiles and local staging. Ready process, eligible local scope, staged draft and independently confirmed write are distinct.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Local Runtime qualification and recovery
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

Use isolated local stores with no external peers. Interrupted staging never substitutes an empty Book; restart resumes the original checkpoint, and local preview or a saved OCR draft creates neither journal nor recipient effects. All named cases below are proposed and remain NotRun; existing Rust or API behavior does not constitute qualification. Execute them only in isolated synthetic fixtures.

## L01

**NotRun.** A restored directory opens without a ready owner store. Runtime reports staged or unavailable, and does not replace it with an empty Book.

## L02

**NotRun.** A previously authorized offline user is revoked before reconnecting. The local copy does not grant protected writes or disclosure beyond current policy.

## L03

**NotRun.** Power dies after an owner commit but before UI reply. Restart resolves original receipt once; another restored device cannot become writer without fresh approval.

## L04

**NotRun.** A local job finishes a review but its assigned domain effect is unresolved. Keep review complete while domain status remains unknown; do not execute a second request.

## L05

**NotRun.** An OCR proposal is locally saved after a receipt scan. It stays a draft when offline; no transfer, notification or journal is inferred.

## L06

**NotRun.** When shutdown begins during pending work, record what reached durable checkpoint and leave remainder resumable; readiness and graceful stop remain distinct.
