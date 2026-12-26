# Ledger: `src/financial/ledger`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

The only place in this crate that talks to the ledger. It holds no balance, no chain and no double-entry check; those are in `kernel/ledger-core` and the store.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `ledger_contract.rs` | The part of `contracts/ports/ledger_port.rs` used here, and the ledger revision expected. |
| `posting_request_binding.rs` | Turns Accounting's instruction into a posting request, unchanged, with its hash. |
| `posting_coordination.rs` | Submit, receive the receipt, verify it. The single posting path. |
| `posting_authority_binding.rs` | Confirms the authority is still valid at the moment of posting, not only when the work was accepted. |
| `commitment_receipt_binding.rs` | Reads the ledger's evidence into a `FinancialReceipt`. |
| `commitment_status_binding.rs` | Asks whether a given `OperationId` was committed. |
| `reversal_binding.rs` | A reversal request, checked by `reversal.rs` in the ledger core. |
| `verification_binding.rs` | Asks for the chain to be verified and reports what the ledger found. |
| `ledger_query_binding.rs` | Reads entries and postings at a checkpoint. |
| `recovery_binding.rs` | After an unclear answer: ask for the status first, submit again only if the ledger says it never arrived. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Lost answer, then a second submission with the same `OperationId`, gives one entry. This is the most important test in the crate.
- A Book under protected journal authorisation is posted only through the protected path in the store. The ordinary path refuses it, and that refusal is passed on.
- A failed chain verification stops posting to that Book and is shown to a person. It is never repaired here.

## Errors

`Refused(ledger reason)`, `CommitUnknown`, `ChainBroken(entry)`, `ProtectedBook`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| LDG-01 | Answer lost after commit, request repeated | One entry; the original receipt |
| LDG-02 | Permission withdrawn between accept and post | Refused; nothing posted |
| LDG-03 | Protected Book, ordinary posting | `ProtectedBook` |
| LDG-04 | Chain check fails | `ChainBroken`; later postings refused |
