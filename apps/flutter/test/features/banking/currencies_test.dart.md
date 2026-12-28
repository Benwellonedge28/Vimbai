# File companion: currencies_test.dart

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Also tests currencies that have ended, places the engine did not send, and an added currency that the Book does not show when it is read again.

**Exact source:** [apps/flutter/test/features/banking/currencies_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/banking/currencies_test.dart)

**Git blob:** `19360c638132192005a85b1f359c0927b04dcbfb` · 4462 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Currencies regression boundary

### Ownership

This file owns isolated Currencies view or request behavior and tested provenance. Retain the existing compatibility behavior at pinned source line 89.

### Does not own

This file does not own live operations, owner records, authorization or rollout claims.

### Invariants

Choice must carry currency code from scoped reference row, not display label or ambient locale.

### Integration

~~~text
Scoped pinned local owner fixture
   ↓
Currencies regression boundary
   ↓
Independent UI regression evidence
~~~

### Scalability

Bound fixture working memory; vary configured batch budget without implying business cardinality ceiling.

### Determinism

Freeze original Book scope, fixture edition and exact observable input and order.

### Resource safety

Use local fixture substitutes, release all handles, and never contact outside destinations.

### Errors

Keep unavailable, rejected, missing, partial and successful distinct.

### Serialization

Preserve scoped identity, source edition, exact values and expected versus observed state.

### Testing

**Proposed; NotRun.** Two labels share Dollars but reference rows USD and CAD; selecting CAD sends only CAD and preserves exact edition.
