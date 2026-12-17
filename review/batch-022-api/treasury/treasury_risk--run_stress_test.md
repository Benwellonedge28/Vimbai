# run_stress_test: API preservation contract

**Domain:** treasury. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 196–201](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/treasury_risk.rs#L196-L201) at Git blob `2260349bc360407a5bcc83b8e3d4552773d88b60`. [Existing file companion](../../../rust/crates/domains/treasury/src/treasury_risk.rs.md).

```rust
pub fn run_stress_test(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    scenario_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Compare explicit stress assumptions and observed source cut; no real-world action or implicit settlement.

## Authority and change boundary

Treasury owns scoped observations, funding terms and recommendations. No payment rails, custody, external transfer initiation, or accounting authority can be inferred. Market data must be qualified separately from the legacy demonstration table.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
