# File companion: post_a_draft_test.dart

**Exact source:** [apps/flutter/test/features/accounting/post_a_draft_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/accounting/post_a_draft_test.dart)

**Git blob:** `aac52840bba6e112d977da5afd0492dc9828bfd0` · 4667 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Post a draft test compatibility fixture

### Ownership

This file owns the existing post a draft test compatibility assertion and a distinct qualification contrast. Retain the existing compatibility behavior at pinned source line 33.

### Does not own

This file does not own production service behavior, source-of-truth writes, or deployment approval.

### Invariants

The existing scoped fixture expresses this compatibility expectation: “posting a draft asks the engine once, at the note\'s own address.” Keep its native expected shape and comparison baseline separate from any new qualified owner result.

### Integration

~~~text
Pinned synthetic fixture with explicit owner evidence status
   ↓
Post a draft test compatibility fixture
   ↓
Compatibility assertion and readiness review
~~~

### Scalability

No product limit is inferred from fixture size. Isolate the cases and report incomplete setup.

### Determinism

Freeze original fixture input, scope, expected shape and cutoff; schedule does not change comparison.

### Resource safety

Use isolated mock or local fixture data, bound I/O and do not execute provider effects.

### Errors

Distinguish incompatible fixture, missing owner data, comparison failure and NotRun.

### Serialization

Retain source fixture field identity and existing wire shape; no new production wire contract.

### Testing

**Proposed; NotRun.** Retain the original “posting a draft asks the engine once, at the note\'s own address” case. Repeat the same pinned fixture against the compatible reader with an unavailable independent source; do not conflate a compatible response shape with qualified data completeness.
