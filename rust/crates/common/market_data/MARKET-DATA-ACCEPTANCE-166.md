# Ownership

This file owns acceptance for 599 new Market Data file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own valuation, accounting, identity, trading execution, custody or transport implementation. It does not manufacture missing quotes.

# Invariants

Common Market Data is design-only. The existing [Finance price update](../../domains/finance/src/investment_monitoring.rs) updates a local holding record from a caller-supplied value. Preserve the legacy interface without treating it as a qualified market observation. Build the read-only market contract independently, with no dependency on Finance in Common.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Market Data qualification and recovery
   ↓
qualified observations and scoped downstream consumers
```

Implement explicit typed owner interfaces and receipt requirements first, then durable effect qualification, read projections, compatibility and cutover.

# Scalability

No semantic limit is imposed on legitimate records. Exercise 501+ authorized fixture entries with scoped budgets and preserve per-account and per-edition evidence.

# Determinism

Freeze source snapshots, scoped identities, exact amounts, policy editions and original operations. Run fail-and-retry cases with expected receipts and cutoffs.

# Resource safety

Use safe Rust and isolated fixture systems. Use synthetic scoped records only. No live orders, financial transfers, private holdings or external requests.

# Errors

Record Pass, Fail, Blocked and NotRun per fixture and backend. Existing tests and structural verification do not qualify new controls.

# Serialization

Fixture evidence carries version, owner source, scoped reference, currency/unit, exact amounts, status and qualifying receipt.

# Testing

## Handoff qualification

M01: ABC without venue stays ambiguous; conflicting payloads at one sequence do not qualify a successor.

Pinned owner: `rust/crates/common/market_data/MARKET-DATA-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## M01

**NotRun.** Ticker ABC maps to two issuers across venues; omit venue and the system returns ambiguity rather than supplying a price.

## M02

**NotRun.** Two payloads share provider sequence but differ in price. Retain conflict and provenance, do not emit either as a newly qualified revision.

## M03

**NotRun.** USD:ZWL is present but no approved time-matched conversion for a third currency; return unavailable rather than identity conversion.

## M04

**NotRun.** A correction ingested February 1 for January 29 does not change a historical view frozen January 31; a later as-of view shows the new revision.
