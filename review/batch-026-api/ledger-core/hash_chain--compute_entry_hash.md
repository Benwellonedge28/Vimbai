# compute_entry_hash: API preservation contract

**Domain:** ledger-core. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 56–56](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/hash_chain.rs#L56-L56) at Git blob `af6e101fc01bb67ca67d6980dae0ba59e1bd15f2`. [Existing file companion](../../../rust/crates/kernel/ledger-core/src/hash_chain.rs.md).

```rust
pub fn compute_entry_hash(prev_hash: &str, payload: &serde_json::Value) -> Result<String, String>
```

## Required behavior and acceptance

Compare historical and canonical stamp forms against original bytes and trusted context; do not rewrite earlier history.

## Authority and change boundary

Ledger Core owns exact numeric and integrity invariants; a verdict is not permission or a durable write. These documents do not modify Ledger Core.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
