# Ownership

This file owns acceptance for 832 new Finance file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

[Legacy trade finance](src/trade_finance.rs) records a paid label without independent settlement evidence. Keep the explicit legacy response; qualified consumers must match an independent receipt and never infer proven settlement from that label.

- `rust/crates/domains/finance/src/trade_finance/mod.rs.md` (planned; not present at the pinned draft head) overlaps [trade_finance.rs](src/trade_finance.rs). Keep the flat implementation active and migrate the root atomically only after import and response compatibility checks.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Finance qualification and recovery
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

F02: USD100 verified minus USD40 committed gives USD60 uncommitted, excluding USD50 forecast.

Pinned owner: `rust/crates/domains/finance/Cargo.toml`. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## F01

**NotRun.** Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name.

## F02

**NotRun.** USD100 verified, USD40 already committed and USD50 forecast income yields USD60 verified uncommitted, not USD110.

## F03

**NotRun.** A trade-finance record carries a legacy paid label but no matched bank receipt. Show settlement unverified and leave owner balance unchanged.

## F04

**NotRun.** Two cases share a projected net value but only one includes full costs; the incomplete case stays provisional and is not ranked as equivalent.

## F05

**NotRun.** An unevaluated performance series is not displayed as 0%; revoking access removes even stale titles from a qualified view.

## F06

**NotRun.** Lose acknowledgement after a durable plan revision; resuming by operation ID returns the saved revision without adding a duplicate.
