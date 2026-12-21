# Ownership

This file owns acceptance for 966 new Npo file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Book membership grants, payment processing, Accounting recognition, ledger posting or regulator acceptance. It does not infer funds received from a promise.

# Invariants

[Legacy pledge processing](src/npo_scale.rs) creates donation and receipt rows for due pledges without independent cash confirmation. Preserve legacy provenance and responses. Qualified issuance must gate on actual verified receipt, apply only the confirmed amount and never interpret old receipt rows as independent bank evidence.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Npo qualification and recovery
   ↓
qualified domain evidence and Accounting intake
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live disbursements, filings, private member data or external requests.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

USD100 restricted with USD70 committed leaves USD30 only for that program; due pledge is not a receipt.

Pinned owner: `rust/crates/domains/npo/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## N01

**NotRun.** A new board edition removes old signing authority. Replaying its old approval against a new edition fails with no fund release or loss of history.

## N02

**NotRun.** USD100 verified restricted to programme A; USD70 committed leaves USD30 eligible. Concurrent independent USD40 request cannot be fully accepted; programme B sees none available.

## N03

**NotRun.** A USD100 pledge becomes due with no receipt; qualified route issues nothing. USD30 confirmed produces at most one receipt for USD30 and keeps USD70 open.

## N04

**NotRun.** A plan targets 100 people, 70 registered and 50 verified deliveries. Report three separate counts; a later revocation blocks identity export without erasing authorized aggregate history.

## N05

**NotRun.** With no observations, a programme does not report zero impact or a pass. Approved aggregate publication does not confirm donor delivery or acceptance.

## N06

**NotRun.** Receipt USD30 and recognition pending do not increase posted ledgers; after a lost posting reply verify original operation before any retry and show exactly one confirmed result.

## N07

**NotRun.** Equal archive and source counts with one changed restriction fails cutover. A restored device with revoked grant cannot resume exports.
