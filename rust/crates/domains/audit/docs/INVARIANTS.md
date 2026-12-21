# Invariants

**Contract:** TRUST3-AU-05 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4108](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4108). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Before publication verify current authorization, immutable issued evidence, valid transition and independent approval where required.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

InvariantViolation leaves prior authoritative data unchanged.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-05-A1)

Try to overwrite an issued opinion; original digest remains and no mutation commits.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns cross-object audit guarantees.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:127` (`pub fn list_engagements(`): Engagement listing exposes owner records in a named collection operation.

Revision 54 source observation at 2187ba166dcc (blob c177f48173ac95409d82d936f7756351946ed029): The design maintains an Audit invariant index.
Proposed protected behavior: Protect same-scope edges and immutable issued versions, disallow disposition without the current hold epoch, and never infer posting from proof of arithmetic.

Reconciliation rule: Each observed engagement entry keeps exact engagement ID, record revision and status evidence; a count cannot establish identity or completeness.

# Integration

```text
authorized scoped source evidence
   ↓
cross-object audit guarantees
   ↓
qualified assurance and reporting consumers
```

# Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

# Determinism

Freeze versioned assumptions, scope, units and stable ordering.

# Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

# Testing

File-specific proposed acceptance (NotRun): Return two mock list results with equal count but changed engagement identities; report them as distinct snapshots and not equivalent coverage.

Proposed acceptance IDs ASX09, ASX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]