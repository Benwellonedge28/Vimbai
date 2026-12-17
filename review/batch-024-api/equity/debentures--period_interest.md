# period_interest: API preservation contract

**Domain:** equity. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 72–77](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/debentures.rs#L72-L77) at Git blob `0e3850a7a6ac0715f7da805a30a8edad9f16eddc`. [Existing file companion](../../../rust/crates/domains/equity/src/debentures.rs.md).

```rust
pub fn period_interest(
    nominal: &Money,
    coupon_percent: &Money,
    outstanding: i64,
    periods: i64,
) -> Money
```

## Required behavior and acceptance

Verify exact base, accrual period and interest basis with qualified quantization.

## Authority and change boundary

Equity owns class, holder and corporate-action evidence. Accounting owns financial interpretation; Ledger Core and qualified writer own journal invariants and commitment. A journal candidate, approval decision or local paid status is not a transfer or external proof.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
