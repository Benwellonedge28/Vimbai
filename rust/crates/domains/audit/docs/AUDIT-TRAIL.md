# AUDIT TRAIL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Record append-only scoped facts with actor reference, resource revision, decision and owner outcome. Attempt, committed action and external observation stay distinct; corrections supersede rather than replace.

## Acceptance and refusal

After lost reply, exact retry resolves one receipt and one event; a timeout never becomes committed. Omit secrets from outward trails.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns scoped trail and completeness.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:183` (`pub fn list_events(`): The compliance module provides a distinct list-events function for stored record observations.

Revision 54 source observation at 2187ba166dcc (blob 19415f35349dbd6797cf0ddd5836bdd4b0090471): The design describes audit trail records.
Proposed protected behavior: Require opening and trusted terminal sequence/digest with contiguous event ordering; classify mismatch, incomplete prefix and verified complete independently.

Reconciliation rule: Retain each event identity and source reference in an audit trail snapshot and expose its cut independently from the summary total.

# Integration

```text
authorized scoped source evidence
   ↓
scoped trail and completeness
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

File-specific proposed acceptance (NotRun): Given two mock event records sharing a display time with different event IDs, preserve both IDs and snapshot cut; no assertion of absent intervening events from equal timestamps.

Proposed acceptance IDs ASX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]