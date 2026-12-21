# File companion: discounts_test.dart

**Exact source:** [apps/flutter/test/features/invoicing/discounts_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/invoicing/discounts_test.dart)

**Git blob:** `f5c2d8d74a6b58f787704ff205a2948f3bde9d0c` · 8296 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Discounts regression boundary

### Ownership

This file owns isolated Discounts view or request behavior and tested provenance. Retain the existing compatibility behavior at pinned source line 170.

### Does not own

This file does not own live operations, owner records, authorization or rollout claims.

### Invariants

Offer preview may show only qualified amount from owner quote; equivalent local estimate is not same evidence.

### Integration

~~~text
Scoped pinned local owner fixture
   ↓
Discounts regression boundary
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

**Proposed; NotRun.** App estimates USD4, owner response quotes USD3.90 at edition Q2; display 3.90, without changing invoice acceptance.
