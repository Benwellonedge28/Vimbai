# applicable: API preservation contract

**Domain:** taxation. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 34–34](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/taxation/src/rates.rs#L34-L34) at Git blob `e2312166f5f632813cfb632680fbef19cf6a16b9`. [Existing file companion](../../../rust/crates/domains/taxation/src/rates.rs.md).

```rust
pub fn applicable(rows: &[Value], tax_type: &str, jurisdiction: &str, day: &str) -> Option<Value>
```

The pinned source describes a legacy fallback including 20% VAT. It is compatibility evidence, not an applicable rate for any jurisdiction.

## Required behavior and acceptance

Compare overlapping rate editions under named jurisdiction and dated precedence proof; fail closed on unresolved conflict.

## Authority and change boundary

Taxation owns qualified scoped determinations and local evidence. Authority acknowledgements, posting receipts and external settlement remain separately witnessed; no filing or payment initiation.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
