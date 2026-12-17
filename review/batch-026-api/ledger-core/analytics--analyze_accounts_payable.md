# analyze_accounts_payable: API preservation contract

**Domain:** ledger-core. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 106–106](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/analytics.rs#L106-L106) at Git blob `b298b8de2ad222e08d1151b7982ad1ecffc96e92`. [Existing file companion](../../../rust/crates/kernel/ledger-core/src/analytics.rs.md).

```rust
pub fn analyze_accounts_payable(request: &Value, today: &str) -> Value
```

## Required behavior and acceptance

Compare scoped AP diagnostics by currency and frozen evidence; no claims of recognized liabilities from caller aggregates.

## Authority and change boundary

Ledger Core owns exact numeric and integrity invariants; a verdict is not permission or a durable write. These documents do not modify Ledger Core.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
