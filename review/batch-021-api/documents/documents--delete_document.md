# delete_document: API preservation contract

**Domain:** documents. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 335–340](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/src/documents.rs#L335-L340) at Git blob `8e0e4e1da24fc29f0ba169a6d399ed9d833cd81b`. [Existing file companion](../../../rust/crates/platform/documents/src/documents.rs.md).

```rust
pub fn delete_document(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    document_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Separate retirement/metadata removal from held or retained immutable bytes; no physical deletion without qualified custody.

## Authority and change boundary

Documents owns immutable admitted original revisions and derivative lineage. Protected disclosure and the source system remain independently authorized.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
