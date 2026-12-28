# Doing things once: `src/idempotency`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

The same request twice has one effect. Works for the network today through `apps/api-server/src/idempotency.rs`; this folder extends it to rules, imports and offline work.

## Files

| File | What it does |
| --- | --- |
| `operation_key.rs` | The caller's key joined to person and Book, so keys cannot collide. |
| `operation_fingerprint_binding.rs` | A hash of operation, revision and input. |
| `idempotency_context.rs` | Key, fingerprint and when it was first seen. |
| `idempotency_requirement.rs` | Whether a key is required. It is, for anything that posts. |
| `duplicate_operation_binding.rs` | Same key, same fingerprint: give back the first outcome. |
| `conflicting_replay.rs` | Same key, different fingerprint: refuse. |
| `commitment_lookup.rs` | Asks the owner whether an `OperationId` took effect. The one lookup used everywhere. |
| `replay_eligibility.rs` | Whether an outcome may be given back. A final one yes; a running one gets "still running". |
| `outcome_recovery.rs` | The claim exists and the outcome does not: look it up, then save it. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- The claim is saved before the work, as the existing layer does.
- Keep the existing answers: the first answer repeated, 422 for a different request, 409 while running.
- A refusal is an outcome and is repeated too. A failure that had no effect may be tried again.
- Claims for postings are kept as long as the entry could be sent again, including by a device that was offline for months. The ledger's own refusal of a repeated reference is the last defence.
- The record keeps hashes, not the request.

## Errors

`ConflictingReplay`, `StillRunning`, `KeyRequired`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| IDM-01 | Existing tests in `apps/api-server` | Pass unchanged |
| IDM-02 | Same key from two people | Two separate operations |
| IDM-03 | Device returns after three months and sends again | One entry |
| IDM-04 | Posting without a key | `KeyRequired` |
