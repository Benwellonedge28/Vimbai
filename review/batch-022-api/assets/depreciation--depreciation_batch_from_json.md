# depreciation_batch_from_json: API preservation contract

**Domain:** assets. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 179–179](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/depreciation.rs#L179-L179) at Git blob `920d434da9f168c40cdbff9664c18357854f1f61`. [Existing file companion](../../../rust/crates/domains/assets/src/depreciation.rs.md).

```rust
pub fn depreciation_batch_from_json(payload: &Value) -> Result<Value, String>
```

## Required behavior and acceptance

Compare JSON amount representation to typed exact arithmetic; unrepresentable legacy amounts refuse instead of rounding silently.

## Authority and change boundary

Assets keeps the register and financial asset lifecycle evidence. Inventory owns planned operational stock adoption, Maintenance owns operational condition, and Accounting/Ledger approve and record financial interpretation. Reuse Common exact types and qualified Calculations interfaces.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
