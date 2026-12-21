# Interoperability

**Contract:** TRUST4-AU-14 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4150](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4150). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Negotiate versioned encoding and semantics; preserve opaque bytes only under admitted profile and never label opaque material verified.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

InteropProfileUnsupported refuses lossless claim when critical lineage cannot survive.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-14-A1)

Receiving codec drops revision and custody identity: exact-mode export refuses.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns audit import and export semantics.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:291` (`pub fn lineage(`): The compliance module returns lineage separately from version-history and event queries.

Revision 54 source observation at 2187ba166dcc (blob 73f5d6ee6ddfbea9946b608ffe77c987985d6a19): The design separates external interoperability from Audit records.
Proposed protected behavior: Validate schema/version and scope, scan unknown fields for lossless preservation, and do not upgrade imported outcome labels into local approved states.

Reconciliation rule: Preserve external reference identity and observed relationship kind when exchanging lineage metadata; equal labels do not identify the same producer record.

# Integration

```text
authorized scoped source evidence
   ↓
audit import and export semantics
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

File-specific proposed acceptance (NotRun): Import synthetic external refs X1 and X2 sharing a label; retain both with original producer namespaces and mark unknown relationship unresolved.

Proposed acceptance IDs ASX08, ASX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]