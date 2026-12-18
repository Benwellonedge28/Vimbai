# Modeled capital and liquidity ratios

Pinned source: [rust/crates/calculations/market_risk/src/regulatory.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/regulatory.rs). Git blob `17f1d60a9dcf8405b03ffba371359fabff2e620e`.

**Observed at the pin.** calculate compares supplied Tier1/total capital to RWA, leverage to assets and liquidity to net loans, with zero guards and threshold flags.

**Implementation and preservation contract.** Keep legacy flags distinct from authoritative compliance, filing or approved policy.

**Acceptance and floor.** Change each denominator independently, test zero RWA and threshold crossing.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).
