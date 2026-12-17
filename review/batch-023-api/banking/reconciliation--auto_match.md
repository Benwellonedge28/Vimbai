# auto_match: API preservation contract

**Domain:** banking. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 338–343](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/reconciliation.rs#L338-L343) at Git blob `6aa6fca88271b16542739d3ea534923577620daa`. [Existing file companion](../../../rust/crates/domains/banking/src/reconciliation.rs.md).

```rust
pub fn auto_match(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    reconciliation_id: &str,
    statement_id: &str,
) -> Result<Value, StoreError>
```

Pinned source documents reference and amount tolerance for automatic matching and notes the historical search scope. Preserve this separately as legacy evidence, not an approval criterion. Target automatic matching requires independently qualified account scope, reference policy and tolerances.

## Required behavior and acceptance

Compare same-reference candidates within an approved rule and scope; tolerance and account/date ties need explicit review. A suggested match is not a posting.

## Authority and change boundary

Banking owns source observations and matching evidence, not custody, transfers or ledger commitment. The same source connection and feed records should remain shared across compatibility fronts.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
