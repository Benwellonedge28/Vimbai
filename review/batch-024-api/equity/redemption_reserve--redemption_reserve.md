# redemption_reserve: API preservation contract

**Domain:** equity. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 78–78](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/redemption_reserve.rs#L78-L78) at Git blob `7b125266d1caeb55442c98c1c0f325278ac30621`. [Existing file companion](../../../rust/crates/domains/equity/src/redemption_reserve.rs.md).

```rust
pub fn redemption_reserve(price: &Money, nominal: &Money, shares: i64) -> Money
```

## Required behavior and acceptance

Compare exact eligible basis and any replacement issue evidence before deriving reserve requirement.

## Authority and change boundary

Equity owns class, holder and corporate-action evidence. Accounting owns financial interpretation; Ledger Core and qualified writer own journal invariants and commitment. A journal candidate, approval decision or local paid status is not a transfer or external proof.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
