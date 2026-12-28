# File companion: cashbook_service.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Reads and writes the cash book. Once the Book has changed its money, the balances are in the present one, and an account shows the currency the engine names for its balance (`balance_currency`). That has no test of its own yet.

**Exact source:** [apps/flutter/lib/features/cashbook/data/cashbook_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/cashbook/data/cashbook_service.dart)

**Git blob:** `4f83f939aaf66b99bd6eef046535feb6cf1e2277` · 13409 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

A numerical reconciliation gap is exact and not settlement or proof of coverage.

## Proposed acceptance (NotRun)

Decode book 12.005001 and statement 12.005000 and assert gap 0.000001 and false agrees; equal exact totals may agree numerically but service must not invent provider statement identity.
