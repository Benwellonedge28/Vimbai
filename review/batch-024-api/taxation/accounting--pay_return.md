# pay_return: API preservation contract

**Domain:** taxation. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 375–380](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/accounting.rs#L375-L380) at Git blob `b1629fff9fd3e8bb3e1be4c7f72d1fa207dfc988`. [Existing file companion](../../../rust/crates/domains/taxation/src/accounting.rs.md).

```rust
pub fn pay_return<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    return_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned module documents fallback rates and the first registered rate that covers the date as legacy behavior. Production eligibility requires qualified legislation/rate evidence and explicit precedence rather than silently promoting those outcomes.

## Required behavior and acceptance

Preserve evidence of an observed outcome or posting separately from payment initiation, which is not authorized here.

## Authority and change boundary

Taxation owns qualified scoped determinations and local evidence. Authority acknowledgements, posting receipts and external settlement remain separately witnessed; no filing or payment initiation.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
