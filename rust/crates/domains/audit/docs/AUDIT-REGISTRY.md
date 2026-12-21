# Audit registry

**Contract:** TRUST3-AU-06 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4109](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4109). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Register tenant-scoped engagement, procedure and framework definitions with stable ID, version, provenance and activation state. Retire only for new bindings.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

DefinitionVersionConflict prevents overwrite of an existing edition.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-06-A1)

Same procedure ID/version with altered rules is rejected and original remains active.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns scoped engagement discovery.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:76` (`pub fn create_engagement(`): The audit registry has an explicit engagement creation entry point before list and lifecycle operations.

Revision 54 source observation at 2187ba166dcc (blob ff3c4cfefb609a204982d8dfbccd270bfb3fb986): The design specifies an audit registry.
Proposed protected behavior: Use stable tenant, Book and engagement IDs; enforce scope before resolved lookups and keep historical aliases read-only with explicit version mapping.

Reconciliation rule: Retain engagement identity, registration sequence and exact input revision; two engagements with identical descriptions must remain independently addressable.

# Integration

```text
authorized scoped source evidence
   ↓
scoped engagement discovery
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

File-specific proposed acceptance (NotRun): Register mock IDs E1 and E2 both labelled Annual review; registry returns two distinct entries and preserves their respective creation revisions.

Proposed acceptance IDs ASX08, ASX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]