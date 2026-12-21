# Offline model

**Contract:** TRUST4-AU-11 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4147](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4147). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Persist provisional offline capture under device incarnation and sequence. Reconcile prior settlement, current authority and exact revision before admission.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

OfflineAuthorityExpired leaves capture provisional.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-11-A1)

Reconnect with expired credential: local note survives but no official approval.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns local Audit drafts and resumed acceptance.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:127` (`pub fn list_engagements(`): The engagement owner exposes a listing of persisted engagement records separately from other functions.

Revision 54 source observation at 2187ba166dcc (blob a4d9d7193825ce994e9501cd1ab3b871bd37216c): The design specifies offline operation independently of authority.
Proposed protected behavior: Store protected drafts with original operation identity and cut; require refreshed authority and a write fence before publication, with safe unknown outcome lookup.

Reconciliation rule: Distinguish offline cached engagement observations from acknowledged current owner editions and independently observed review outcome.

# Integration

```text
authorized scoped source evidence
   ↓
local Audit drafts and resumed acceptance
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

File-specific proposed acceptance (NotRun): Given a mock cache at edition one and owner currently unavailable, list cached observation with stale provenance, not a verified current review result.

Proposed acceptance IDs ASX05, ASX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]