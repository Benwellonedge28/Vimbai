# update_relationship: API preservation contract

**Domain:** banking. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 138–143](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/relationship.rs#L138-L143) at Git blob `d958b6a8abf979c683cf3f51f46fcba1e8931e68`. [Existing file companion](../../../rust/crates/domains/banking/src/relationship.rs.md).

```rust
pub fn update_relationship(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    relationship_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Conditionally update exact profile and independent consent evidence; no new bank transfer authority.

## Authority and change boundary

Banking owns source observations and matching evidence, not custody, transfers or ledger commitment. The same source connection and feed records should remain shared across compatibility fronts.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
