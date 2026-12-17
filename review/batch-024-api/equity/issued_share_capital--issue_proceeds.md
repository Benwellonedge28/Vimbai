# issue_proceeds: API preservation contract

**Domain:** equity. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 39–39](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/issued_share_capital.rs#L39-L39) at Git blob `5142dc6bbc8b0a3d6ac9e77404a5a1319efb638b`. [Existing file companion](../../../rust/crates/domains/equity/src/issued_share_capital.rs.md).

```rust
pub fn issue_proceeds(price: &Money, shares: i64) -> Money
```

## Required behavior and acceptance

Reconcile share quantity, nominal basis, premium and precise currency proceeds with documented inputs.

## Authority and change boundary

Equity owns class, holder and corporate-action evidence. Accounting owns financial interpretation; Ledger Core and qualified writer own journal invariants and commitment. A journal candidate, approval decision or local paid status is not a transfer or external proof.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
