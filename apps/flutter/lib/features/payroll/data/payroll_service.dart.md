# File companion: payroll_service.dart

## As built, 2026-12-26

The service speaks to the engine's [pay runs](../../../../../../rust/crates/domains/payroll/src/payroll_runs/mod.rs.md). It no longer calls
`/calc/payroll-accounting-process`, which fills in rates nobody chose.

| Call | Engine address |
| --- | --- |
| `runs`, `open` | `GET /accounting/pay-runs?period=`, `GET /accounting/pay-runs/{id}` |
| `workOut`, `change` | `POST /accounting/pay-runs`, `PUT /accounting/pay-runs/{id}` |
| `approve`, `cancel`, `post` | `POST /accounting/pay-runs/{id}/…` |
| `inTheBooks` | `GET /accounting/payroll?period=`, for the entry's date and accounts |

A pay line the app does not know is an error, not another kind of line. Amounts travel as exact decimal text. A refusal is repeated in the engine's
own words.

**Exact source:** [apps/flutter/lib/features/payroll/data/payroll_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/payroll/data/payroll_service.dart)

**Git blob:** `ce8e3244b13c0a07e91bd989a35cca578166f06d` · 13959 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Deduction components sum exactly and a balanced proposed payroll preview is not a durable disbursement or journal.

## Proposed acceptance (NotRun)

Use synthetic fine-precision deductions including zero and assert exact computed total; fake preview must emit no posting or cash transfer call.
