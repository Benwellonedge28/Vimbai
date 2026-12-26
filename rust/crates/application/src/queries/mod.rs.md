# Queries: `src/queries`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Reading. A query changes nothing and says how complete and how fresh its answer is.

## Files

| File | What it does |
| --- | --- |
| `query.rs` | A typed query. |
| `query_envelope.rs` | As received: reference, input, page request, consistency wanted. |
| `query_handler.rs` | `QueryHandler` trait. Receives a read-only context, so it cannot be given a command's ports. |
| `query_dispatch.rs` | Resolve, validate, authorise, run, attach completeness. |
| `query_execution.rs` | Runs the handler within its time and row budget. |
| `query_result.rs` | The answer with its checkpoint, completeness and next cursor. |
| `consistency/snapshot_binding.rs` | Keeps a multi-page read on one snapshot when the store offers one. |
| `consistency/checkpoint_binding.rs` | The last ledger entry the answer includes. |
| `consistency/freshness_binding.rs` | How old a cached answer may be before it is refused. |
| `consistency/completeness_binding.rs` | What the figure leaves out, such as entries not yet posted (ADR-013, decision 7). |
| `pagination/cursor_binding.rs` | An opaque cursor tied to the query, the scope and the sort. Refused if any of them changed. |
| `pagination/continuation.rs` | Resumes from a cursor by record id, so a row written meanwhile cannot cause a skip. |
| `pagination/bounded_results.rs` | The largest page a deployment allows, and a flag when more exists. |
| `streaming/query_stream.rs` | Produces rows as they are read, for exports too large to hold. |
| `streaming/result_stream.rs` | What the receiver sees. Ends with a trailer giving the count and checkpoint, so a cut-off stream is recognisable. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `query_authorization.rs` | [`src/security/enforcement/query_enforcement.rs`](../security/mod.rs.md) |

## Rules

- An incomplete answer is labelled. It is never returned as if it were the whole.
- Reaching a limit is reported. `store_list` stops at its cap today without saying so; a query built here must say so.
- A field the caller may not see is removed and named as withheld, not shown as empty or zero.

## Errors

`InvalidCursor`, `TooStale`, `TimedOut`, `SnapshotLost`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| QRY-01 | 501 rows, page limit 500 | 500 rows, a cursor, and "more exists" |
| QRY-02 | Cursor from Book A used in Book B | `InvalidCursor` |
| QRY-03 | Three entries wait to be posted | Figure returned and the three counted as left out |
| QRY-04 | Stream cut half way | No trailer; receiver reports it incomplete |
| QRY-05 | Row added between page 1 and page 2 | No row skipped or repeated |
