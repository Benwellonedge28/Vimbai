# Errors and results: `src/error.rs` and `src/result.rs`

Design only. Neither Rust file exists and every test is **NotRun**. Governed by [the master design](../APPLICATION-DESIGN.md).

## Purpose and scope

One page for `src/error.rs` and `src/result.rs`.

## Files

| File | What it does |
| --- | --- |
| `src/error.rs` | `ApplicationError`: a class from the table below, a stable code, a message for people, and whether an effect may have happened. |
| `src/result.rs` | `ApplicationResult<T>`. An `Err` means the operation was not accepted or could not be answered. An accepted operation that ends badly is an `Ok` holding an `OperationOutcome`. |

## Rules

| Class | Meaning | May it be sent again with the same id? |
| --- | --- | --- |
| `InvalidInput` | Cannot be understood | After correcting it, with a new id |
| `Unauthorized` | Not allowed | After access is given |
| `ApprovalRequired` | Waits for someone | No need; it continues when approved |
| `UnsupportedCapability` | No owner has built it | No |
| `Conflict` | Something changed or clashes | After reading again |
| `Rejected` | The owner refused | No |
| `DependencyUnavailable` | A needed part is down; nothing happened | Yes |
| `PartialCompletion` | Some of it happened | Continue the same operation |
| `UncertainCommitment` | It may have happened | Ask; do not send again |
| `RecoveryRequired` | Stopped half way | Continue the same operation |
| `ResourceExhausted` | A limit was reached | Yes, later |

- The code is the contract. Wording may change and may be translated.
- No code decides anything by reading the message.
- A message never holds a secret, another Book's data or a database error text.
- Each owner's error is mapped by a listed case. An unlisted one becomes `UncertainCommitment` if a change had been sent, or `DependencyUnavailable` if not.

## Errors

This page defines them.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| ERR-01 | Owner returns a kind not listed, after a write was sent | `UncertainCommitment` |
| ERR-02 | Message translated | Same class and code |
| ERR-03 | Store reports a table name in its error | Not in the message |
