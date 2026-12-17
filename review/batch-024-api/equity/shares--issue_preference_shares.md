# issue_preference_shares: API preservation contract

**Domain:** equity. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 205–210](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/src/shares.rs#L205-L210) at Git blob `47c267893806f09e6c66f7353ff446f390a9e7d8`. [Existing file companion](../../../rust/crates/domains/equity/src/shares.rs.md).

```rust
pub fn issue_preference_shares<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    class_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

The pinned source explicitly states that it builds and returns a journal alongside the record but does not post it. Treat locally advanced workflow states as distinct from external settlement or durable Ledger commitment.

## Required behavior and acceptance

Verify issue quantity, nominal and premium split at exact class revision and source evidence before recognizing.

## Authority and change boundary

Equity owns class, holder and corporate-action evidence. Accounting owns financial interpretation; Ledger Core and qualified writer own journal invariants and commitment. A journal candidate, approval decision or local paid status is not a transfer or external proof.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
