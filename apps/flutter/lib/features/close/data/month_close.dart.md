# File companion: month_close.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Which month can be closed now.

| Rule | Where it is tested |
| --- | --- |
| A Book whose year starts on the 15th closes its own months | "a Book whose year starts on the 15th closes its own months" in `apps/flutter/test/features/close/close_the_month_test.dart` |

**Exact source:** [apps/flutter/lib/features/close/data/month_close.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/close/data/month_close.dart)

**Git blob:** `81e5c59ee43c785caa956d515e9001f4bd0d60ea` · 10229 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Current and previously closed months are separate temporal inputs and must not depend on provider order.

## Proposed acceptance (NotRun)

Supply a pinned today and reversed ordered prior closes, verifying unchanged latest result and explicit state for an unclosed month; no close operation from reducing rows.
