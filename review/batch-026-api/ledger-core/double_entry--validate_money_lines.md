# validate_money_lines: API preservation contract

**Domain:** ledger-core. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 100–100](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/double_entry.rs#L100-L100) at Git blob `16c54f9c3e16f6af4c693f9d31a2503030928714`. [Existing file companion](../../../rust/crates/kernel/ledger-core/src/double_entry.rs.md).

```rust
pub fn validate_money_lines(lines: &[(Money, Money)]) -> ValidationReport
```

The pinned module distinguishes legacy float normalization from the exact Money path. Exact totals and their representational limits must remain distinct from reference tolerance or wire rendering.

## Required behavior and acceptance

Accept only exact qualified Money lines, with exactly one positive side and equality in the applicable currency context.

## Authority and change boundary

Ledger Core owns exact numeric and integrity invariants; a verdict is not permission or a durable write. These documents do not modify Ledger Core.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
