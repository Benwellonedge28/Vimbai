# suggestions: API preservation contract

**Domain:** treasury. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 361–365](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/treasury/src/cash_optimization.rs#L361-L365) at Git blob `927dced3d149c549a73676f448d7396c3be78e1a`. [Existing file companion](../../../rust/crates/domains/treasury/src/cash_optimization.rs.md).

```rust
pub fn suggestions<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    company_id: &str,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Resolve original recommendation revision and dependencies; no implied execution or live balance mutation.

## Authority and change boundary

Treasury owns scoped observations, funding terms and recommendations. No payment rails, custody, external transfer initiation, or accounting authority can be inferred. Market data must be qualified separately from the legacy demonstration table.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
