# apply_for: API preservation contract

**Domain:** invoicing. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 332–339](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/invoicing/src/discounts.rs#L332-L339) at Git blob `462992b96a941933bdaa04bec31eef96bf19f011`. [Existing file companion](../../../rust/crates/domains/invoicing/src/discounts.rs.md).

```rust
pub fn apply_for<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    total: &Money,
    customer_id: &str,
    date: &str,
    asked: &[String],
) -> Result<Applied, StoreError>
```

## Required behavior and acceptance

Apply ordered approved rules to a frozen line set; compare exact stage-by-stage residuals before accepting.

## Authority and change boundary

Invoicing owns the invoice and its lifecycle. Documents owns the exact stored artifact. Payments supplies observations only; Accounting and the Ledger writer retain financial authority. Separate reversible draft edits from linked issued corrections.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
