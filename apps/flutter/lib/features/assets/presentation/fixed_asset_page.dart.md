# File companion: fixed_asset_page.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| A gain or a loss is shown only for a price that is a figure. Since 2026-12-27 | `a price nobody could read promises no gain and no loss` in `apps/flutter/test/features/assets/fixed_assets_page_test.dart` |

**Exact source:** [apps/flutter/lib/features/assets/presentation/fixed_asset_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/assets/presentation/fixed_asset_page.dart)

**Git blob:** `39b9b509c98dcf0a8a2b2bc2707d33fd7f203eff` · 19151 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: Asset detail charge-history evidence

### Ownership

This file owns Own the local Flutter asset detail charge-history evidence boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The detail shows Nothing has been charged yet when _history is empty. Keep the legacy display for complete qualified history only, and distinguish unavailable charge history from zero assessed depreciation or verified absence of charges.

### Integration

~~~text
Synthetic asset reference and charge-history snapshot
   ↓
Asset detail charge-history evidence
   ↓
Local fixed asset detail summary
~~~

### Scalability

Render a bounded window of charge evidence; an empty visible range does not certify no history.

### Determinism

Match charge history to asset ID and accounting period, not displayed asset name or code alone.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Preserve exact written-off and carrying values and scoped historical receipt IDs. New grade is presentation only.

### Testing

**Proposed; NotRun.** Compare a failed history read, a non-empty history truncated to no visible rows, and complete empty history. Do not enter disposal or posting flows.
