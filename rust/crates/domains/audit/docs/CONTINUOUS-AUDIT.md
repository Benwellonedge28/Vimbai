# Continuous audit

**Contract:** TRUST4-AU-03 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4137](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4137). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Evaluate approved versioned rules over contiguous scoped source cut. Advance committed watermark on covered batches only; alerts are observations before review.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

MonitoringCoverageGap freezes coverage boundary.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-03-A1)

Receive batches 19 and 21 without 20: keep watermark 19 and mark incomplete.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns continuous evidence intake.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:183` (`pub fn list_events(`): The compliance module exposes an event collection query separately from version history.

Revision 54 source observation at 2187ba166dcc (blob 7a833d52fe56c75a1bc00dc939a0e3921093a6bb): The design provides continuous audit beyond point-in-time fieldwork.
Proposed protected behavior: Checkpoint at the last published input sequence; resume exact subscriber/engagement and rule generation; a gap pauses qualification but not historical readback.

Reconciliation rule: Track recurring audit observation cuts by event identity and source sequence, recording incomplete cuts without marking the entire stream reviewed.

# Integration

```text
authorized scoped source evidence
   ↓
continuous evidence intake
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

File-specific proposed acceptance (NotRun): Give a synthetic event stream with two observed events and one missing event reference in a stated cut; show two observations, one gap and incomplete review.

Proposed acceptance IDs ASX03, ASX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]