# File companion: exchange_differences_page.dart

**Exact source:** [apps/flutter/lib/features/accounting/presentation/exchange_differences_page.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/lib/features/accounting/presentation/exchange_differences_page.dart)

**Git blob:** `2668dcf1829216e36cff9f1b65085bc7f82bdba9` · 6994 bytes · mode `100644`

**Profile and scope:** Flutter presentation. Scope applies to this pinned file only. [Implementation profiles](../../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../../FLUTTER-DESIGN.md).


## Reconciled implementation contract: FX presentation distinguishes zero from missing basis

### Ownership

This file owns Own the local Flutter fX presentation distinguishes zero from missing basis boundary without changing source calculations or established widget behavior for verified inputs.

### Does not own

This file does not own No platform authentication, remote requests, payment or ledger effects, access decisions, or financial interpretation.

### Invariants

The page's figure uses net sign and zero when choosing gained wording, and a missing row reference falls back to the date. Keep the existing readable fallback while qualifying identifiable FX observations by independent date, currency and basis instead of inventing gain or source identity.

### Integration

~~~text
Synthetic FX result rows, exact units and coverage
   ↓
FX presentation distinguishes zero from missing basis
   ↓
Read-only FX difference view
~~~

### Scalability

Render visible rows at a fixed cut and retain a partial-status badge if a bounded result is incomplete.

### Determinism

Distinguish zero net, nonzero positive and negative; never derive reference identity from formatted dates.

### Resource safety

Use bounded local fixture data, cooperative view cancellation where applicable, and no credentials, sensitive data or remote resources.

### Errors

Give the named read/decode/coverage state a typed unavailable or incompatible result; verified empty/zero remains distinct and a refusal changes no owner state.

### Serialization

Keep exact amounts, labels and basis references separate; a blank reference is not rewritten into an owner reference.

### Testing

**Proposed; NotRun.** Render zero net, missing basis, and a gain with no reference, verifying different status and a display-only date fallback.
