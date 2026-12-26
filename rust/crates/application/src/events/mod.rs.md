# Events: `src/events`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Telling the rest of the system what happened, after it really happened. Delivery belongs to `platform/events`.

## Files

| File | What it does |
| --- | --- |
| `event_contract_binding.rs` | Event names and revisions, as their owner publishes them. |
| `operation_event_context.rs` | Operation, scope, time and cause attached to each event. |
| `domain_event_binding.rs` | An event that a domain says occurred. |
| `commitment_event_binding.rs` | "This was posted", made only from a `FinancialReceipt`. |
| `outbox_binding.rs` | Saves the event in the same commit as the change. |
| `publication_coordination.rs` | Sends saved events, in order for each Book. |
| `publication_status.rs` | Waiting, sent or failed, with the number of tries. |
| `event_recovery.rs` | After a restart, sends what is saved and not marked sent. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `correlation_binding.rs` | [`src/context/correlation_context.rs`](../context/mod.rs.md) |

## Rules

- No commit, no event. A commit always has its event, even if it is sent late.
- An event may arrive twice. It has an id so the receiver can tell.
- An event says what happened and to which record. Private content is fetched by whoever is allowed to.
- A web address or a "200 OK" is never the source of a business event.

## Errors

`OutboxUnavailable` (the change is not made), `EventRevisionUnknown`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| EVT-01 | Crash after commit, before sending | Sent after the restart |
| EVT-02 | Commit fails | No event |
| EVT-03 | Sent, answer lost | Sent again with the same id |
| EVT-04 | Event for a pay run | No names or amounts per person |
