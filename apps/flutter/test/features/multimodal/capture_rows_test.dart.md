# File companion: capture_rows_test.dart

**Exact source:** [apps/flutter/test/features/multimodal/capture_rows_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/multimodal/capture_rows_test.dart)

**Git blob:** `f1e794824fa6fa28522a8b0c3058b8e9d8122336` · 6871 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Capture Rows regression boundary

### Ownership

This file owns isolated Capture Rows view or request behavior and tested provenance. Retain the existing compatibility behavior at pinned source line 62.

### Does not own

This file does not own live operations, owner records, authorization or rollout claims.

### Invariants

Preserve supported payload aliases and input provenance while distinguishing missing timestamp from default time.

### Integration

~~~text
Scoped pinned local owner fixture
   ↓
Capture Rows regression boundary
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

**Proposed; NotRun.** Camel-case payload retains exact time and source; a second record without time remains unknown, not now.
