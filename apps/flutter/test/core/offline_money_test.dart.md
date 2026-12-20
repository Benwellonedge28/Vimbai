# File companion: offline_money_test.dart

**Exact source:** [apps/flutter/test/core/offline_money_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/core/offline_money_test.dart)

**Git blob:** `595305e871a6f4e16b69b9bd3c31a98393d918de` · 2982 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../FLUTTER-DESIGN.md).


## Offline money test exact result contract

### Ownership

This file owns the named compatibility fixture for offline money test and its additional isolated comparison. Retain existing compatibility behavior at pinned source line 53.

### Does not own

This file does not own runtime test implementation, owner data mutation, or production approval.

### Invariants

Offline persisted money round-trips at actual minor-unit precision, keeping original readback evidence.

### Integration

~~~text
Pinned synthetic fixture with exact amounts, explicit source state and local mock
   ↓
Offline money test exact result contract
   ↓
Compatibility test and independent evidence review
~~~

### Scalability

Avoid fixture volume limits in the public contract; report incomplete synthetic setup distinctly.

### Determinism

Freeze seed values, expected readback and original test revision.

### Resource safety

Run only isolated Dart test prerequisites with bounded work; do not call a real provider.

### Errors

Distinguish missing input, invalid input, typed refusal and a valid exact zero.

### Serialization

Keep actual fields, compatible output shape and typed readback state; no new production encoding.

### Testing

**Proposed; NotRun.** Store two synthetic values differing by 0.000001 in isolated test storage and require distinct readbacks after a reopen.
