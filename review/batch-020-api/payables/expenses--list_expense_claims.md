# list_expense_claims: API preservation contract

**Domain:** payables. **Status:** Proposed; product tests NotRun.  
**Verified declaration:** [source lines 124–129](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/payables/src/expenses.rs#L124-L129) at Git blob `0792c246e4880d53dc71fb41a33260b7adc6e6a2`. [Existing file companion](../../../rust/crates/domains/payables/src/expenses.rs.md).

```rust
pub fn list_expense_claims(
    graph: &(impl Graph + ?Sized),
    scope: &BookScope,
    company_id: &str,
    payload: &Value,
) -> Result<Value, StoreError>
```

## Required behavior and acceptance

Compare complete pending/approved/rejected listings at a pinned frontier, without filtering after unsafe disclosure.

## Authority and change boundary

Payables owns obligation administration and qualified views; financial balances, commitment and receipts remain authoritative at the qualified Ledger writer. An approved claim is not a settlement.

Stage the change in Safe Rust. First pin a qualified legacy consumer fixture (or explicitly record that no qualified consumer is known), the intended call path and feature profile. Compare the observable contract on the pinned and candidate versions, including the above boundary. If the legacy result conflicts with qualified domain authority, record the mismatch and version or restrict the compatibility path rather than silently preserve a defect. A build or direct-function pass is not proof of HTTP or deployed profile behavior. Record the candidate revision, fixture, receipt or readback as applicable, and required reviewer. No test was executed by preparing this contract.
