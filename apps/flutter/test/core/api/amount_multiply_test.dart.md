# File companion: amount_multiply_test.dart

**Exact source:** [apps/flutter/test/core/api/amount_multiply_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/core/api/amount_multiply_test.dart)

**Git blob:** `9f3dad5942f78e2a460c21a6c90d636d70f2fc23` · 2471 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Amount multiply test exact result contract

### Ownership

This file owns the named compatibility fixture for amount multiply test and its additional isolated comparison. Retain existing compatibility behavior at pinned source line 31.

### Does not own

This file does not own runtime test implementation, owner data mutation, or production approval.

### Invariants

Apply a single half-to-even rounding at the six-place output boundary after exact multiplication, never per-factor rounding.

### Integration

~~~text
Pinned synthetic fixture with exact amounts, explicit source state and local mock
   ↓
Amount multiply test exact result contract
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

**Proposed; NotRun.** Multiply 0.000005 by 0.5 and expect 0.000002; multiply 0.000007 by 0.5 and expect 0.000004 in the separate tie fixture.
