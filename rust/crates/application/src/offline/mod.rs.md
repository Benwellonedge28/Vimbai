# Offline: `src/offline`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Working without a connection, and joining up afterwards. Exchange and conflicts belong to `platform/offline-sync`; signed offline journals to `domains/security`.

## Files

| File | What it does |
| --- | --- |
| `offline_context.rs` | Which device, since when, and how old its data is. |
| `offline_capability.rs` | Which operations may run offline. |
| `offline_operation_policy_binding.rs` | For each operation, one of the six kinds below. |
| `local_execution_binding.rs` | Runs it on the device through the same use case. |
| `local_authority_binding.rs` | What this device may do by itself, with limits and an end date. |
| `operations/offline_command.rs` | A change made offline, signed by the device. |
| `operations/offline_query.rs` | A read of local data, with its age. |
| `operations/provisional_operation.rs` | Done here, to be confirmed later. Always shown as provisional. |
| `operations/deferred_operation.rs` | Written down and not done yet. |
| `synchronisation/operation_exchange_binding.rs` | Sends waiting operations in order, with their original ids. |
| `synchronisation/commitment_reconciliation.rs` | Turns each into confirmed or refused. |
| `synchronisation/conflict_binding.rs` | Two changes to one thing, settled by its owner's rule. |
| `synchronisation/convergence_evidence.rs` | Both sides ended with the same entries. |
| `recovery/reconnect_coordination.rs` | On connecting: check authority, send, receive, compare. |
| `recovery/pending_operation_resolution.rs` | Whatever is still waiting, and why. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

| Kind | What the device does |
| --- | --- |
| Locally authoritative | Completes it here |
| Delegated | Completes it within its limits |
| Provisional | Does it, marked as provisional |
| Deferred | Keeps it for later |
| Online required | Refuses, and says so |
| Conflicted | Waits for the owner's rule |

- The device's clock is not trusted for order. Recorded time is set when the entry is accepted.
- A refusal after connecting reaches the person who did the work. It is never dropped quietly.
- Authority that ended while offline does not cover what was done after it ended.
- A Book on one computer with no server is locally authoritative. It never needs a server (APP-069).

## Errors

`OnlineRequired`, `LocalLimitReached`, `DeviceNotTrusted`, `RefusedOnSync(reason)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| OFF-01 | Forty sales offline, connection drops half way through sending | Forty entries |
| OFF-02 | Last item sold on two devices | One confirmed; the other goes to its seller to settle |
| OFF-03 | Device reported stolen, then connects | Nothing accepted |
| OFF-04 | Device clock a year ahead | Correct recorded time |
