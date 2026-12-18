# list_crr_requirements: API preservation contract

**Domain:** equity. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 307–311](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/share_redemption.rs#L307-L311) at Git blob `bed568f50592f7905c785c659c21ffd5db2a523e`. [Existing file companion](../../../rust/crates/domains/equity/src/share_redemption.rs.md).

```rust
pub fn list_crr_requirements<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    status: Option<&str>,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

List eligible reserve requirements and unfulfilled obligations without turning missing proceeds into zero.

## Authority and change boundary

Equity owns class, holder and corporate-action evidence. Accounting owns financial interpretation; Ledger Core and qualified writer own journal invariants and commitment. A journal candidate, approval decision or local paid status is not a transfer or external proof.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
