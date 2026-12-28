# Contracts and ports: `src/contracts`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

The Rust traits that let this crate use the rest of Vimbai without depending on how any part is built. A port exists only where a test or a second implementation needs to stand in for the real thing.

## Files

| File | What it does |
| --- | --- |
| `command_contract.rs` | `Command` trait: its `OperationReference`, its input type, its outcome type. |
| `query_contract.rs` | `Query` trait: the same for reads, plus the consistency it needs. |
| `operation_contract.rs` | What commands and queries share: descriptor, scope and validation of input. |
| `execution_contract.rs` | What an executor promises: at most one running attempt per `OperationId`, and an outcome for every accepted operation. |
| `outcome_contract.rs` | Requires every outcome to be one of the variants in `operations/operation_outcome.rs`. |
| `capability_contract.rs` | How an owner declares a capability and its revision. |
| `transaction_contract.rs` | How an operation states what must commit together. See `transactions`. |
| `recovery_contract.rs` | `resolve(OperationId)`: every operation that can be interrupted must be able to say what happened. |
| `authority_contract.rs` | The question put to Security and the answer expected back. |
| `ports/domain_port.rs` | Marker and shared error mapping for a port onto a business domain. Each domain's own trait sits in the use-case folder that needs it, with only the calls that folder makes. |
| `ports/calculation_port.rs` | Runs a registered calculator by name and revision. |
| `ports/ledger_port.rs` | Submit a prepared journal, look up a commitment, read the ledger. No balance arithmetic. |
| `ports/persistence_port.rs` | Stores this crate's own records: operations, plans, checkpoints. Not a way to reach another part's records. |
| `ports/security_port.rs` | Ask for a decision; discharge an obligation. |
| `ports/runtime_port.rs` | Submit background work, cancel it, ask its status. |
| `ports/event_port.rs` | Write a business event in the same transaction as the change it reports. |
| `ports/external_operation_port.rs` | Talk to an outside provider through Platform Integrations. |
| `validation/contract_validation.rs` | Checks at start-up that every registered operation has a handler, a descriptor and the ports it names. |
| `validation/compatibility_validation.rs` | Checks a new revision still accepts what the previous one accepted, or is marked as a breaking change. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A port carries typed values. Passing `serde_json::Value` through a port is allowed only for the existing calculators, which take it today.
- A port never returns "ok" for work it did not do. A capability that is not built answers `NotBuilt`.
- A port error says whether the effect certainly did not happen or might have. The caller treats the two differently.
- Dependency direction is rule R7 in `docs/architecture/dependency-rules.md`: this crate may use every layer below it, and only apps and suites may use this crate.

## Errors

`HandlerMissing`, `PortMissing`, `IncompatibleRevision`. Port failures are `NotDone(reason)` or `Unknown(reason)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CON-01 | Operation registered without a handler | Start-up fails and names it |
| CON-02 | Ledger port times out after sending | `Unknown`, not `NotDone` |
| CON-03 | Revision 2 drops an input field that revision 1 required callers to send | Accepted as compatible |
| CON-04 | Revision 2 requires a new field with no default | `IncompatibleRevision` unless marked breaking |
