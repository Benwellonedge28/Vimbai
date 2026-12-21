# Testing

**Contract:** TRUST4-AU-18 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4153](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4153). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Seed exact scoped records and pin independent assertions over completeness, authority, retention and issuance. Record runtime traces and build context.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

AuditFixtureUnqualified cannot count as a pass.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-18-A1)

Setup drops one evidence item and oracle catches fixture incompleteness before executing the approval assertion.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns assurance verification and negative fixtures.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:267` (`pub fn audit_report(`): The engagement owner exposes a read-side audit report summary that counts finding states.

Revision 54 source observation at 2187ba166dcc (blob 9b4ce254b6d4b203b5adb1a98e1a54052e630aaf): The design defines the Audit testing lane.
Proposed protected behavior: Record exact run description and observed receipt, compare original and retry state, and distinguish missing owners or environment from a successful result.

Reconciliation rule: Test summary provenance separately from sample and review outcome, including both explicit empty and unavailable evidence sets.

# Integration

```text
authorized scoped source evidence
   ↓
assurance verification and negative fixtures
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

File-specific proposed acceptance (NotRun): Exercise two report fixtures with zero findings, first with known complete procedure population and second missing coverage evidence; results distinguish empty observed list from incomplete qualification.

Proposed acceptance IDs ASX05, ASX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]