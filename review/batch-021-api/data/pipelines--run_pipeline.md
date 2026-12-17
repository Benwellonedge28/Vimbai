# run_pipeline: API preservation contract

**Domain:** data. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 108–113](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/data/src/pipelines.rs#L108-L113) at Git blob `f6e30a418ca6755cb96bb89fdd28c62928c204d3`. [Existing file companion](../../../rust/crates/domains/data/src/pipelines.rs.md).

```rust
pub fn run_pipeline(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    pipeline_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned module describes configuration records and simulated runs with no data rows processed. A completed step/status shape is not production data-processing evidence.

## Required behavior and acceptance

Distinguish legacy step/status simulation from actual accepted source cut and row processing; an empty pipeline must not be relabelled as production ingestion.

## Authority and change boundary

Data owns scoped metadata and qualified import/backup coordination. Artifact/custody owners prove bytes, persistence proves publication; accounting effects remain separately authorized.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
