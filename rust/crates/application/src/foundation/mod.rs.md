# Foundation: `src/foundation`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

The words every other folder uses to name an operation: what it is, which attempt this is, and what caused it. Nothing here reads a store, asks for permission or knows about money.

## Files

| File | What it does |
| --- | --- |
| `application.rs` | `Application`: the value a host builds once at start-up. Holds the operation registry and the ports from `contracts/ports`. Has no global state, so two may exist in one process (tests, a local runtime beside a server). |
| `application_service.rs` | `submit(command)`, `ask(query)` and `status(OperationId)`: the only three doors a host calls. |
| `capability.rs` | `Capability`: something an owner can do, such as "post a journal" or "read a statement". States are `Available`, `NotBuilt`, `Disabled(reason)`. |
| `capability_reference.rs` | Name and revision of a capability, as text that is stable across releases. |
| `operation_reference.rs` | Name and revision of a kind of operation, for example `invoice.issue@1`. |
| `operation_identity.rs` | `OperationId`: identifies one intended act. Chosen by the caller, or minted once when the operation is accepted. Every retry carries the same one. |
| `operation_revision.rs` | A whole number that rises when the meaning of an operation changes. Never reused. |
| `operation_descriptor.rs` | Everything the registry knows about an operation; the fields are listed in `registry/metadata`. |
| `execution_reference.rs` | `(OperationId, attempt)`. Tells two attempts at the same act apart in logs and evidence. |
| `correlation.rs` | `CorrelationId`: groups operations that belong to one request or one run. For reading only; it never decides anything. |
| `causation.rs` | The `OperationId` or rule occurrence that directly caused this one. Absent when a person started it. |
| `provenance.rs` | How the act arrived: a person on a named client, a rule, an import, another deployment. Kept with the outcome. |
| `clock_binding.rs` | `Clock` trait with one method, now, to the microsecond. The real one reads `vimbai_common::clock`; tests supply a fixed one. |
| `invariants.rs` | One function per invariant that is checked in more than one folder. An invariant used once stays beside its use. |
| `prelude.rs` | Re-exports of the names above, for use inside this crate only. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- `Money`, dates, identifiers and hashes come from `vimbai_common`. This folder adds none of its own.
- An `OperationId` is opaque. No code may read a time, a person or a Book out of it.
- If the clock cannot be read, no operation starts. A guessed time would end up in the ledger.
- `CorrelationId` and causation are never accepted as proof of who is asking.

## Errors

`ClockUnavailable`, `InvalidReference` (empty, too long or malformed name).

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| FND-01 | The same act submitted twice with one `OperationId` | Same id, attempts 1 and 2 |
| FND-02 | Clock returns nothing | `ClockUnavailable`; no port is called |
| FND-03 | Two `Application` values with different ports | Neither sees the other's operations |
| FND-04 | Reference `invoice.issue` without a revision | `InvalidReference` |
