# File companion: config.dart

**Exact source:** [apps/flutter/lib/app/config.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/app/config.dart)

**Git blob:** `6919cfa07fe17f25398522484219ecad41c1096f` · 2022 bytes · mode `100644`

**Profile and scope:** Mobile entry/config. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Implementation upgrade

Keep build-selected API base and compatibility route suffixes separate from live capability status; constructing a route is not a readiness check.

## Proposed acceptance (NotRun)

Build fixtures with two declared API bases and verify accounting and bank-feed suffixes are identical on each base. Neither URL composition itself should send an HTTP request.
