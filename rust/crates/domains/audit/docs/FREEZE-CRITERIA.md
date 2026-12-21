# Freeze criteria

**Contract:** TRUST4-AU-16 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4155](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4155). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Freeze an engagement evidence cut only after required source receipts, procedure versions and unresolved exceptions are independently reviewed. Pin immutable manifests.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

FreezeEvidenceIncomplete leaves candidate unsealed.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-16-A1)

Drop an admitted measure’s required source revision; previous freeze is unchanged and new one cannot activate.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns qualification evidence gates.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:272` (`pub fn version_history(`): The compliance module exposes explicit resource version history independent of engagement findings.

Revision 54 source observation at 2187ba166dcc (blob 4973883564629c9749d6b7a9681d5475f7fef3a0): The design lists freeze criteria.
Proposed protected behavior: Require evidence for exact schema, build, test profile, cut and each required fixture; unknown and NotRun cannot be counted as passed or rolled forward.

Reconciliation rule: Freeze review basis by exact evidence edition set and cut; later version availability must not change the frozen reference list automatically.

# Integration

```text
authorized scoped source evidence
   ↓
qualification evidence gates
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

File-specific proposed acceptance (NotRun): Mock versions V1 and V2 with freeze reference V1 and new V3; frozen report retains referenced V1 and independently notes newer versions available.

Proposed acceptance IDs ASX11, ASX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]