# Ownership

This file owns acceptance for 616 new Equity file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own legal rulings, Book grants, payment execution, Accounting recognition, ledger posting or custody.

# Invariants

[Legacy dividend handling](src/shares.rs) stores paid and payment-journal text as a local record. Preserve old paths and responses; only an independent payment observation or a scoped Ledger Services receipt can qualify its respective state.

- `rust/crates/domains/equity/src/reserves/mod.rs.md` (planned; not present at the pinned draft head) overlaps [reserves.rs](src/reserves.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Equity qualification and recovery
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

E02: reconcile 100 authorized, 60 issued and 40 unissued separately from cash evidence; replay does not increase issued units.

Pinned owner: `rust/crates/domains/equity/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## E01

**NotRun.** A share certificate draft and a proposed holder change do not increase verified shares or give access to the Book.

## E02

**NotRun.** 100 shares authorized and 60 issued with confirmed register receipt leaves 40 unissued. Missing cash receipt remains unresolved; replay cannot increase share count.

## E03

**NotRun.** Legacy paid status for USD100 with USD60 verified leaves USD40 unsettled; no separate posting is inferred from a journal-text field.

## E04

**NotRun.** A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled.

## E05

**NotRun.** Two share registers total the same units with different holder assignments. Block cutover and retain history unchanged until reconciled.
