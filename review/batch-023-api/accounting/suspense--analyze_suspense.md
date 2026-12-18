# analyze_suspense: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 117–117](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/suspense.rs#L117-L117) at Git blob `ef766f769d4ace2c3a6f911a79f99992d46dc68f`. [Existing file companion](../../../rust/crates/domains/accounting/src/suspense.rs.md).

```rust
pub fn analyze_suspense(request: &SuspenseRequest) -> SuspenseResult
```

## Required behavior and acceptance

Analyze exact unresolved debits and credits with source evidence; balanced totals alone don't explain their origin.

## Authority and change boundary

Accounting owns interpretation, policy, reconciliation and posting intent. Reuse canonical Common and Calculations. Ledger Core validates and qualified writer evidence proves actual immutable commitment.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
