# Verification: `src/verification`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../APPLICATION-DESIGN.md).

## Purpose and scope

Checks, from evidence, that an operation did what it says. Used in tests, in recovery and by auditors.

## Files

| File | What it does |
| --- | --- |
| `operation_verification.rs` | Runs every check below that applies to one operation. |
| `outcome_verification.rs` | The outcome matches its step results. |
| `evidence_verification.rs` | Each reference exists, is current and concerns this operation. |
| `contract_verification.rs` | Input and output fit the published contract. |
| `conformance_binding.rs` | Gives an owner's implementation a standard set of tests to pass before its port is used. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

### Do not create these

The master names them, but another file does the job. Building both would give two owners for one thing.

| Named in the master | Use instead |
| --- | --- |
| `commitment_verification.rs` | [`src/transactions/financial/commitment_verification.rs`](../transactions/mod.rs.md) |
| `dependency_verification.rs` | [`src/coordination/verification/dependency_verification.rs`](../coordination/mod.rs.md) |
| `consistency_verification.rs` | [`src/consistency/consistency_verification.rs`](../consistency/mod.rs.md) |
| `recovery_verification.rs` | [`src/recovery/verification/recovery_verification.rs`](../recovery/mod.rs.md) |

## Rules

- It reads what owners say. It never works out a balance to compare.
- A check that could not run is `NotChecked`. That is not a pass.
- Verifying changes nothing, so it can be repeated at any time.

## Errors

`EvidenceMissing(which)`, `Contradiction(between)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| VER-01 | Outcome completed, receipt missing | `EvidenceMissing` |
| VER-02 | Ledger not reachable | `NotChecked` |
| VER-03 | Verified twice | Same answer; nothing written |
