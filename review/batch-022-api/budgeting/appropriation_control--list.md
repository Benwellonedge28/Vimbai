# list: API preservation contract

**Domain:** budgeting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 95–100](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/appropriation_control.rs#L95-L100) at Git blob `1e4c6bd5e23ffe358e144fdc7ff27082719e550c`. [Existing file companion](../../../rust/crates/domains/budgeting/src/appropriation_control.rs.md).

```rust
pub fn list<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    company_id: &str,
    department: &str,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

List exact plan revisions and reserved/spent facts separately with complete authorized scope.

## Authority and change boundary

Budgeting owns assumptions, staged plans and approved planning revisions. Actual financial state belongs to independent owners. A scenario or spend-limit check does not authorize payment or financial recognition.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
