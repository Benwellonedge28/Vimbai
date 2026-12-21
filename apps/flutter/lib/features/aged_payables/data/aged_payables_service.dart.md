# File companion: aged_payables_service.dart

**Exact source:** [apps/flutter/lib/features/aged_payables/data/aged_payables_service.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/aged_payables/data/aged_payables_service.dart)

**Git blob:** `66850504935672dc0675bdcb58f6919cdccbb7c0` · 7471 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Implementation upgrade

Age status is positive elapsed days supplied for the source bill, not proof of supplier settlement or inferred credit.

## Proposed acceptance (NotRun)

Decode prior/current due-day values 1 and 0, keeping their captured exact amounts and supplier identities; only first is late and neither has a fabricated payment fact.
