# Audit opinions

**Contract:** TRUST4-AU-01 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4135](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4135). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Issue from exact approved conclusion and admitted opinion profile; pin signatory authority, scope and limitations. Amend by linked successor.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

OpinionBasisStale blocks issue after underlying change.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-01-A1)

Change conclusion after signoff; revision requires new approval and prior issued opinion remains intact.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns governed opinion issuance.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 1788334b6c18ab5896682e5dbead1604edccc261): The companion already requires exact approved conclusion and linked successor editions.
Proposed protected behavior: Reserve issuance IDs by scope and operation; atomically persist edition bytes reference, signer generation and disposition; same key with changed basis is conflict.

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:502` (`pub fn generate_audit_report(payload: &Value) -> Value {`): The compliance module provides a report-shaped response from a supplied payload.

Reconciliation rule: A report rendering cannot assert issuance of an opinion without a separately identified approved report edition.

# Integration

```text
authorized scoped source evidence
   ↓
governed opinion issuance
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

File-specific proposed acceptance (NotRun): Render two drafts of one synthetic audit report; both retain draft status and no issued opinion record appears.

Proposed acceptance IDs ASX04, ASX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
