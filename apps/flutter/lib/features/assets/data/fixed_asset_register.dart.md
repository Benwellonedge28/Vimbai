# File companion: fixed_asset_register.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested, in `apps/flutter/test/features/assets/fixed_asset_register_test.dart` |
| --- | --- |
| The month's charge is worked out on every digit. Until 2026-12-27 an asset of more than nineteen digits, counting its six decimal places, was shown a charge of nothing | `a charge on an asset of thirty digits is a figure and not nothing` |
| A cost that could not be read gives a charge that is unreadable | `a cost nobody could read gives a charge nobody could read` |

**Exact source:** [apps/flutter/lib/features/assets/data/fixed_asset_register.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/assets/data/fixed_asset_register.dart)

**Git blob:** `423728e40fe5403ee37b590ff73e3431aab56eb0` · 17147 bytes · mode `100644`

**Profile and scope:** Flutter data/service. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Asset register historic status versus carrying total

### Ownership

This file owns Own the local Flutter asset register historic status versus carrying total boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The decoder defaults null arrays to empty, sorts by decreasing net book value then lowercase name, and includes only held assets in worthNow while preserving disposed assets in history. Qualification requires complete source coverage and stable asset IDs for tied rows.

### Integration

~~~text
Synthetic versioned assets with held or historical classification
   ↓
Asset register historic status versus carrying total
   ↓
Local holding summaries and register history
~~~

### Scalability

Bound payload decode and retained asset pages without silently treating truncation as an empty register.

### Determinism

Keep exact carrying amounts and held status at the report date; use scoped IDs as tiebreakers only in the qualified view.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Retain existing history and sort semantics; a new coverage field cannot rewrite disposed asset classifications.

### Testing

**Proposed; NotRun.** Use one held and one historical disposed asset with equal names and amounts; only held contributes to worth, and a null array is not a verified empty register.
