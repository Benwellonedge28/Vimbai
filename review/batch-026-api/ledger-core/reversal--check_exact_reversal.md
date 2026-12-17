# check_exact_reversal: API preservation contract

**Domain:** ledger-core. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 20–23](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/reversal.rs#L20-L23) at Git blob `88b7bf2d04fd341db02e9782c07f6d00bb86bd7a`. [Existing file companion](../../../rust/crates/kernel/ledger-core/src/reversal.rs.md).

```rust
pub fn check_exact_reversal(
    original: &[ExactMovement<'_>],
    reversal: &[ExactMovement<'_>],
) -> bool
```

## Required behavior and acceptance

Compare exact scoped original and proposed inverse with linked evidence, counts and amount equality; failed check does not create effect.

## Authority and change boundary

Ledger Core owns exact numeric and integrity invariants; a verdict is not permission or a durable write. These documents do not modify Ledger Core.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
