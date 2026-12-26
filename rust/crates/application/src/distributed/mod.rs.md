# Distributed work: `src/distributed`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

One operation across several machines of the same installation. Agreement between machines is left to the database and Runtime.

## Files

| File | What it does |
| --- | --- |
| `distributed_context.rs` | Which machines take part. |
| `execution_location.rs` | Where the work runs. |
| `authority_location.rs` | Which machine may decide for this Book now. |
| `operation_partition.rs` | Divides work by Book, so one Book's work stays in one place. |
| `coordination/distributed_operation.rs` | One operation with parts on several machines. |
| `coordination/participant_binding.rs` | One machine's part, and its derived id. |
| `coordination/coordination_status.rs` | Each part's state as last reported, and when. |
| `coordination/completion_binding.rs` | Finished when every part has evidence. |
| `authority/authority_epoch_binding.rs` | A number that rises each time the deciding machine changes. |
| `authority/fencing_binding.rs` | Sent with every write, so the store refuses an old decider. |
| `authority/authority_resolution.rs` | Asks who decides now. |
| `recovery/participant_failure.rs` | A machine stopped. Its parts are looked up, then moved. |
| `recovery/partition_recovery.rs` | Machines could not see each other and now can. |
| `recovery/outcome_reconciliation.rs` | Compares what each believed with what the store holds. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- Silence is not failure. A machine that does not answer may still be writing. The rising number is what protects the data.
- Without a store that can refuse an old number, only one machine may write to a Book.
- Most installations have one machine. There this folder does nothing and costs nothing.

## Errors

`NotTheDecider(current)`, `EpochOutdated`, `ParticipantUnknown`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| DST-01 | Old decider wakes and writes | Refused; `EpochOutdated` |
| DST-02 | One of three machines stops during a batch | Its items finish elsewhere, once each |
| DST-03 | One machine only | Same results as without this folder |
