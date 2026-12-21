# File companion: aged_receivables_service.dart

**Exact source:** [apps/flutter/lib/features/aged_receivables/data/aged_receivables_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/aged_receivables/data/aged_receivables_service.dart)

**Git blob:** `d69d33c2c0533d9e6189666f71afb7894b5d4ccd` · 7526 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

A customer credit is distinct from an invoice allocation; current comparison depends on exact canonical wire formatting and must not silently normalize absent amounts.

## Proposed acceptance (NotRun)

Decode canonical zero owed with known credit, then a fixture missing owed representation; only explicit canonical owed zero qualifies as the known credit case.
