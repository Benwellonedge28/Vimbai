# Ownership

This file owns acceptance for 294 new Currency file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own FX observations, cash custody, ledger posting, legal status determinations, or financial recognition decisions.

# Invariants

[Common currencies](../src/currencies.rs) uses a two-decimal fallback for display but rejects unknown codes in authoritative lookup. Preserve both explicit routes and keep fallback formatting outside qualified Money writes.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Currency qualification and recovery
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

C02: display 123.45 without rewriting exact 123.450001; never infer a legacy replacement mapping.

Pinned owner: `rust/crates/common/currency/CURRENCY-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## C01

**NotRun.** A local token and a fiat code share a display label. They cannot be summed or converted by alias, and no official tender status is inferred.

## C02

**NotRun.** Keep 123.450001 exact in storage; a two-decimal view may show 123.45 but cannot rewrite posting input or approve settlement rounding.

## C03

**NotRun.** An old currency and replacement share a name but no approved mapping. Keep original value legible and block conversion instead of assuming a 1:1 ratio.

## C04

**NotRun.** Verify that unknown code cannot be posted with the compatibility display scale and a known zero amount stays exact without inventing an FX rate.
