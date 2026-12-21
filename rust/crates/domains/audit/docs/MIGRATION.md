# Migration

**Contract:** TRUST4-AU-15 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4151](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4151). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Inventory source IDs and semantics, stage mapping, reconcile counts/edges then do one governed cutover. Preserve unknown provenance explicitly.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

MigrationReconciliationFailed leaves source authority active.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-15-A1)

Unmapped issued opinion anchor blocks that scope without erasing legacy opinion.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns staging, reconciliation and activation.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:272` (`pub fn version_history(`): The compliance module exposes source resource version history through a specific query.

Revision 54 source observation at 2187ba166dcc (blob 4b218596f242972f5c72d322b1131a48b888fdbc): The companion calls for scoped staging and governed cutover.
Proposed protected behavior: Require issued edition basis resolvability, evidence digests, versioned links and distinct IDs before activation; leave original authority active on mismatch.

Reconciliation rule: Historical migration mapping preserves original resource identity and version references, and labels cannot select a missing predecessor automatically.

# Integration

```text
authorized scoped source evidence
   ↓
staging, reconciliation and activation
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

File-specific proposed acceptance (NotRun): Mock legacy IDs A and B sharing description, migration maps A and leaves B unresolved; preserve both original IDs, and B has no inferred new record.

Proposed acceptance IDs ASX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]