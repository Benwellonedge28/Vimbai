# journal_link_order: API preservation contract

**Domain:** ledger-core. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 103–105](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/hash_chain.rs#L103-L105) at Git blob `af6e101fc01bb67ca67d6980dae0ba59e1bd15f2`. [Existing file companion](../../../rust/crates/kernel/ledger-core/src/hash_chain.rs.md).

```rust
pub fn journal_link_order<'a>(
    links: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Option<Vec<usize>>
```

## Required behavior and acceptance

Verify deterministic linked ordering with gaps and branching outside qualified sequence surfaced, not sorted into a valid chain by guess.

## Authority and change boundary

Ledger Core owns exact numeric and integrity invariants; a verdict is not permission or a durable write. These documents do not modify Ledger Core.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
