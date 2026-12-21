# File companion: measures_reading.dart

**Exact source:** [apps/flutter/lib/features/progress/data/measures_reading.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/progress/data/measures_reading.dart)

**Git blob:** `2c0322a1b52ded87ddcae3253069b454e84d6f4d` · 6154 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

MeasureRow decoding retains an optional value and problem; preserve validated unit and source evidence for each row rather than treating absent/malformed values as zero. A leading row may carry an error but may not display an invented amount.

## Proposed acceptance (NotRun)

For the same approved report interval, send leading money value '0', leading percent value null with a named problem, and a money row with invalid text. Assert exact zero appears only on the first, the second retains problem without value, and the third is invalid; leading order remains source order.
