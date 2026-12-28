# Compatibility: `src/compatibility`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Keeping what already works working while the new parts arrive.

## Files

| File | What it does |
| --- | --- |
| `legacy_calculation_surface.rs` | Keeps the package name `vimbai_calculation_surface` and its public functions until every user has moved. |
| `legacy_store_error.rs` | Maps `StoreError` to the errors in `error.rs`, and back for old callers. |
| `legacy_automation_actions.rs` | Accepts `post_depreciation` and `close_period` as saved in Books today. |
| `contract_revision.rs` | Which input and output revisions are still accepted, and until when. |
| `migration_binding.rs` | Marks which old route or function each new operation replaces. |
| `compatibility_verification.rs` | Runs the old tests through the new path and compares the answers. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `legacy_realtime.rs` | [`src/calculations/compatibility/realtime_facade.rs`](../calculations/mod.rs.md) |
| `legacy_json.rs` | [`src/calculations/compatibility/legacy_json.rs`](../calculations/mod.rs.md) |
| `operation_alias.rs` | [`src/registry/compatibility/operation_alias.rs`](../registry/mod.rs.md) |

## Rules

- An old way in calls the new use case. It never keeps its own copy of the work.
- Nothing old is removed until no user is left, shown by a search and by use counts.
- Today some callers look for "already recorded" or "already closed" in an error sentence. Give those cases their own error first; then remove the text matching. The text is not a contract.

## Errors

`RevisionRetired(replacement)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| CMP-01 | Every existing test of `realtime.rs` | Passes unchanged |
| CMP-02 | Saved rule with `close_period` | Runs |
| CMP-03 | Wording of a refusal changes | Same outcome as before |
