# Ownership

This file owns acceptance for 438 new Commodities file contracts at `2187ba166dcc30a77bdfd54f24547caff9a3f0cb` and compatibility with existing implementations.

# Does not own

This file does not own inventory, prices, trade, biological or chemical procedures, hazardous-use information, regulatory findings or Accounting recognition.

# Invariants

[Assets inventory valuation](../../calculations/performance_measures/src/inventory.rs) provides legacy inventory calculations; commodity identity and approved specification evidence never replace inventory ownership, costing methods or Accounting recognition.

# Integration

```text
repository-pinned owner references and isolated synthetic fixtures
   ↓
Commodities qualification and recovery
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

K02: equal 25 kg quantities do not make differently graded lots interchangeable.

Pinned owner: `rust/crates/common/commodities/COMMODITIES-DESIGN.md`. This suite does not assert that a crate is active at this path. Use only isolated synthetic fixtures. The original named cases are preserved and remain **NotRun**. Static checks do not qualify implementation.

## K01

**NotRun.** Two commodity grades have the same market nickname: keep separate identities and require an explicit mapping before accepting a product reference.

## K02

**NotRun.** Two lots both weigh 25 kg but carry different approved grades. Keep exact quantity comparable without classing the goods as interchangeable.

## K03

**NotRun.** A supplier claims country of origin without independent evidence. Keep supplier claim tagged, never presenting it as verified certification.

## K04

**NotRun.** Two imports have the same row counts but one commodity points to the wrong grade. Refuse qualified activation and preserve original metadata.
