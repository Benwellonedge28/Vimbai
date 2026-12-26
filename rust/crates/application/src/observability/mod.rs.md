# Observability: `src/observability`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

What someone running Vimbai can see about how it is working, without seeing anyone's business.

## Files

| File | What it does |
| --- | --- |
| `operation_observation.rs` | One line for each operation: kind, outcome, time taken. |
| `operation_metrics.rs` | Counts and times by kind and outcome. |
| `operation_trace.rs` | The steps of one operation, and how long each took. |
| `failure_observation.rs` | What failed, by error class, and whether it was tried again. |
| `completion_observation.rs` | How long operations wait, and the oldest still open. |
| `audit_evidence_binding.rs` | Sends audit records to Audit. Logs are not audit. |
| `diagnostic_redaction.rs` | The last check before anything is written out. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `correlation_binding.rs` | [`src/context/correlation_context.rs`](../context/mod.rs.md) |

## Rules

- No amounts, names, account numbers, tokens or free text in logs or metrics.
- Metric labels come from fixed lists. A Book id is never one; it goes in traces only.
- If logging fails, the operation still finishes. If audit fails where audit is required, it does not.
- Uncertain operations have their own count and an alert by age. That number matters most.

## Errors

`AuditUnavailable`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| OBS-01 | Log target full | Work continues |
| OBS-02 | Audit needed and not available | Operation refused before its commitment point |
| OBS-03 | A secret inside an error message | Removed |
