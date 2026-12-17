# commit_protected_reversal: API preservation contract

**Domain:** accounting. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 1402–1407](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/ledger_book.rs#L1402-L1407) at Git blob `b731637df0705af6ef46e90deb17a36e310a53f0`. [Existing file companion](../../../rust/crates/domains/accounting/src/ledger_book.rs.md).

```rust
pub fn commit_protected_reversal<G: Graph + ?Sized>(
    graph: &G,
    scope: &BookScope,
    reversal: &PreparedReversal,
    security: &JournalSecurityGuard,
) -> Result<Value, StoreError>
```

The pinned source documents exact decimal amounts and differentiated verification of exact and legacy stamp encodings. Qualify the actual named snapshot and retain the verification grade; no legacy stamp normalization or compatibility pass can substitute for a current owner receipt.

## Required behavior and acceptance

Commit only exact admitted reversal and resolve unknown receipt by same identity; original entry remains immutable.

## Authority and change boundary

Accounting interprets scoped evidence with versioned policy. Ledger Core owns posting invariants and an admitted writer proves durable outcomes. Common and Calculations remain canonical. No statutory determination, custody, payroll disbursement or other external effect is inferred.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
