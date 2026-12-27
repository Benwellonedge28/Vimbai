# File companion: month_trend.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The months run from the first month of the financial year.

| Rule | Where it is tested |
| --- | --- |
| The months run from the first month of the financial year | "a year from July has its own months" in `apps/flutter/test/features/trend/year_trend_test.dart` |

**Exact source:** [apps/flutter/lib/features/trend/data/month_trend.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/trend/data/month_trend.dart)

**Git blob:** `74b920cf0c88a2af361a52519a7e9a0b39d920c1` · 4866 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

YearTrend currently infers isWhole solely from unread count. A qualified annual total requires each of the exact intended period keys once, matching financial scope and coverage; an empty list or a duplicate month must not satisfy whole-year coverage.

## Proposed acceptance (NotRun)

Provide 12 readable month rows with one month repeated and one absent; require partial coverage despite 12 observations and unread=0. Provide all approved months once, including an observed zero month, and verify exact year sum, distinct from a silent sum of an empty list.
