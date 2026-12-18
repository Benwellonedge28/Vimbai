# reconcile_bank_transaction: API preservation contract

**Domain:** banking. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 158–163](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/integration.rs#L158-L163) at Git blob `42a81d24a493581fd626d58385601591f9036b9d`. [Existing file companion](../../../rust/crates/domains/banking/src/integration.rs.md).

```rust
pub fn reconcile_bank_transaction(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    connection_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

Pinned source documents one shared BankConnection and feed record model across the integration and bank-feed surfaces. Metadata gaps between the two representations do not imply distinct underlying connections.

## Required behavior and acceptance

Bind same underlying feed fact and reconciliation effect with unchanged source identity; individually verify match evidence.

## Authority and change boundary

Banking owns source observations and matching evidence, not custody, transfers or ledger commitment. The same source connection and feed records should remain shared across compatibility fronts.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
