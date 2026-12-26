# Transactions: `src/transactions`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

What must be saved together, and what to do when that is not possible.

## Files

| File | What it does |
| --- | --- |
| `transaction_context.rs` | The open unit of work, handed to the steps inside it. |
| `transaction_boundary.rs` | Declares which steps share one commit. Steps on different stores cannot. |
| `transaction_coordinator.rs` | Chooses between one atomic commit and saved multi-step progress, from the boundary and what the store supports. |
| `transaction_requirements.rs` | What a use case needs, for example "journal and receipt together". |
| `transaction_outcome.rs` | `Committed(receipt)`, `RolledBack` or `Unknown`. |
| `atomic/atomic_operation.rs` | A group of writes the store can commit as one. |
| `atomic/unit_of_work_binding.rs` | Connects to the store's own transaction. No second transaction mechanism. |
| `atomic/commitment_binding.rs` | Reads the store's proof that the commit happened. |
| `atomic/rollback_binding.rs` | Confirms nothing was saved. An unconfirmed rollback is `Unknown`. |
| `multi_step/durable_progress.rs` | Saves each step's state before and after it, through `orchestration/checkpoints`. |
| `multi_step/completion_tracking.rs` | Which steps are final, and which still matter. |
| `financial/accounting_instruction_binding.rs` | The instruction Accounting prepared, by reference and hash. |
| `financial/ledger_commitment_binding.rs` | Requires the journal and its receipt in one commit. |
| `financial/financial_receipt.rs` | `FinancialReceipt`: entry id, entry hash, instruction hash, `OperationId`, recorded time. The only accepted proof that money moved in the accounts. |
| `financial/commitment_verification.rs` | Checks a receipt matches the instruction and that the entry is in the chain. |
| `uncertainty/uncertain_commitment.rs` | A commit whose answer was lost: what was sent, to where, and when. |
| `uncertainty/outcome_resolution.rs` | Asks `idempotency/commitment_lookup.rs` what happened, and turns `Unknown` into `Committed` or `RolledBack`. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `multi_step/operation_plan.rs` | [`src/orchestration/orchestration_plan.rs`](../orchestration/mod.rs.md) |
| `multi_step/compensation_binding.rs` | [`src/coordination/compensation/compensation_binding.rs`](../coordination/mod.rs.md) |
| `uncertainty/recovery_binding.rs` | [`src/recovery/interruption/uncertain_operation.rs`](../recovery/mod.rs.md) |

## Rules

- Ask the store before promising. `supports_atomic_posting_receipts()` is false for the legacy graph store, so there a posting that needs a receipt is refused rather than split in two.
- A call to an outside provider is never inside a database transaction. The intention is saved first, then the call, then the result.
- A receipt is issued by the owner. This crate never constructs one.

## Errors

`AtomicityUnavailable(store)`, `CommitUnknown`, `ReceiptMismatch`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| TXN-01 | Store cannot save journal and receipt together | `AtomicityUnavailable`; no journal |
| TXN-02 | Connection drops during commit | `Unknown`, resolved by lookup |
| TXN-03 | Receipt for a different instruction | `ReceiptMismatch` |
| TXN-04 | One plan spans the store and a bank provider | Saved multi-step progress, not one transaction |
