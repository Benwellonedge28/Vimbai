# Fault injection tests: `tests/fault_injection`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Each file breaks one thing on purpose and checks the books afterwards. They run on SQLite and PostgreSQL through stand-in ports that fail on command.

## Files

| File | What it does |
| --- | --- |
| `crash_before_commit.rs` | Stop just before the commit. Expect nothing posted, and a retry that posts once. |
| `crash_during_commit.rs` | Cut the connection while committing. Expect `Uncertain`, then the truth from the store. |
| `crash_after_commit.rs` | Stop after the commit, before the outcome is saved. Expect one entry after resuming. |
| `commitment_response_lost.rs` | Drop the ledger's answer. Expect the original receipt on asking. |
| `event_publication_failure.rs` | Event service down. Expect the entry committed and the event sent later. |
| `document_creation_failure.rs` | The document cannot be made after posting. Expect the entry to stand and the document to be tried again. |
| `document_delivery_failure.rs` | Sending fails. Expect the invoice to stay issued. |
| `partial_batch_failure.rs` | Three of a hundred refused. Expect 97 done and three named. |
| `concurrent_period_close.rs` | Two closes and a posting at once. Expect one close and no lost entry. |
| `duplicate_automation_occurrence.rs` | The same due time handed to two workers. Expect one effect. |
| `expired_authority.rs` | Permission ends while waiting. Expect refusal at the commitment point. |
| `revoked_authority.rs` | Permission withdrawn between two steps. Expect the second not to run. |
| `database_unavailable.rs` | Store down at each step in turn. Expect no false success. |
| `runtime_unavailable.rs` | Background service down. Expect the work saved and sent later. |
| `network_partition.rs` | Two machines cannot see each other. Expect one to write. |
| `external_provider_failure.rs` | Provider fails before, during and after. Expect three different outcomes. |
| `offline_reconnection.rs` | Connection drops during sync. Expect each operation once. |
| `checkpoint_recovery.rs` | Checkpoint missing, old or altered. Expect refusal, not a guess. |
| `compensation_failure.rs` | The correction fails too. Expect both facts reported. |

## Rules

- Every test ends with the same three checks: the ledger balances, the chain verifies, and no `OperationId` has two entries.
- Failures come at named points, not after random waits, so a failing test fails every time.
- Each test also runs with no failure injected, to prove that the set-up itself works.

## Errors

None. A test that could not start its store is `NotRun`, never passed.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| FLT-01 | Remove the lookup in `recovery` | `crash_after_commit.rs` fails, which proves the test can catch it |
| FLT-02 | Whole set on SQLite and PostgreSQL | Same outcomes |
