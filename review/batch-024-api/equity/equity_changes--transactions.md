# transactions: API preservation contract

**Domain:** equity. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 94–99](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/equity_changes.rs#L94-L99) at Git blob `97670701a1b10d324a6945a4bce3697174c6c23f`. [Existing file companion](../../../rust/crates/domains/equity/src/equity_changes.rs.md).

```rust
pub fn transactions<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    company_id: &str,
    transaction_type: Option<&str>,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Page contributions, distributions and other changes by fixed cut and independently authorized scope.

## Authority and change boundary

Equity owns class, holder and corporate-action evidence. Accounting owns financial interpretation; Ledger Core and qualified writer own journal invariants and commitment. A journal candidate, approval decision or local paid status is not a transfer or external proof.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
