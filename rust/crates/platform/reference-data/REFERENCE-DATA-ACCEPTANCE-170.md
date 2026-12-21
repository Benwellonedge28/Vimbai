# Ownership

This file owns acceptance for 719 new Reference Data file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Reference Data is design-only here. [Common currencies](../../common/src/currencies.rs) owns currency and exact-money behavior; its legacy display helper supplies a default scale for unknown codes while authoritative currency lookup refuses them. Preserve that separation. Dataset publication cannot invent code semantics, laws, rates, or accounting policy.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Reference Data qualification and recovery
   ↓
scoped read consumers and semantic authorities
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

Test effective date separately from import date in R04; keep the previously issued March snapshot byte-stable and link the later view to the corrected reference edition. With incomplete range in R05 keep the prior active edition; with equal counts in R06 compare the exact stable aliases and owner IDs before activation, then recover a lost reply by the original operation ID.

Pinned owner: `rust/crates/platform/reference-data/REFERENCE-DATA-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## R01

**NotRun.** A new unsupported currency string is not assumed to be a known two-decimal currency in a qualified operation.

## R02

**NotRun.** Two source codes with equal names refer to different jurisdictions. Keep stable distinct IDs and flag ambiguous lookup instead of conflating them.

## R03

**NotRun.** A verified package allows local use but not export. Do not publish its contents, even when an operator can see registry metadata.

## R04

**NotRun.** Correction ingested April 5 applies from March 1. An as-reported March 31 snapshot stays unchanged; the April view resolves the correction explicitly.

## R05

**NotRun.** Lose final chunk of a dataset package: verification and activation stop; previous qualified edition remains and the downloader resumes the missing range only.

## R06

**NotRun.** Two editions have the right counts but an alias changed owner. Block cutover; resolve a lost activation receipt through original operation lookup.

## R07

**NotRun.** A private-source activation event reaches a public telemetry view only as a permitted redacted status. Omitted ownership evidence blocks acceptance.
