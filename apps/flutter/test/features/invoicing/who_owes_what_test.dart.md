# File companion: who_owes_what_test.dart

**Exact source:** [apps/flutter/test/features/invoicing/who_owes_what_test.dart](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/invoicing/who_owes_what_test.dart)

**Git blob:** `6ce995b98b2ae011952a7356a75853c41b44d691` · 4151 bytes · mode `100644`

**Profile and scope:** Flutter tests. Scope applies to this pinned file only. [Implementation profiles](../../../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../FLUTTER-DESIGN.md).


## Who Owes What evidence regression fixture

### Ownership

This file owns isolated who owes what outcome verification and compatibility. Retain the existing compatibility behavior at pinned source line 34.

### Does not own

This file does not own production owner behavior, external actions, rollout readiness or authorization.

### Invariants

Group receivables by immutable customer identity, not equal customer captions.

### Integration

~~~text
Pinned synthetic local owner and exact requested fixture scope
   ↓
Who Owes What evidence regression fixture
   ↓
Independent UI or endpoint regression evidence
~~~

### Scalability

Bound fixtures and preserve distinct evidence across configured batch sizes; no business semantic cardinality limit.

### Determinism

Freeze synthetic owner, exact input order, identity and checkpoint.

### Resource safety

Use local fixture-only substitutes and release handles; never write production or contact external destinations.

### Errors

Keep missing, rejected, partial, externally unobserved and successful states distinct.

### Serialization

Record exact typed inputs, declared basis, compatibility and expected versus observed results.

### Testing

**Proposed; NotRun.** Two C1 invoices USD30 and USD20 sum to USD50 in one row; C2 shares the caption and remains separate.
