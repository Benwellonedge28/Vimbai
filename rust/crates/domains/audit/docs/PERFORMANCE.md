# Performance

**Contract:** TRUST4-AU-17 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4152](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4152). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Profile evidence intake, immutable verification and report queries with scoped fixture. Record missing pages, refusals and partial coverage independently of latency.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

PerformanceRunUnqualified if scoped completeness or resource measurement is absent.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-17-A1)

Abort verification early; report missing coverage and do not include aborted run in successful verified throughput.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns work budgeting for assurance.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:127` (`pub fn list_engagements(`): The current implementation has an explicit collection function for engagement records.

Revision 54 source observation at 2187ba166dcc (blob a1dc42826bd067fcd8dd06e21f70206648bf991a): The design states performance responsibilities.
Proposed protected behavior: Page within memory and I/O budgets and pin a stable cut; limit exhaustion returns a resumable cursor, never silently truncated completeness or sample counts.

Reconciliation rule: Collection performance budgets must not change semantics of discovered count or silently qualify incomplete coverage; expose whether additional data remains.

# Integration

```text
authorized scoped source evidence
   ↓
work budgeting for assurance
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

File-specific proposed acceptance (NotRun): Mock a collection of three engagement IDs with budget admitting two per view; return two and an explicit continuation or incomplete state, not a complete two-record population.

Proposed acceptance IDs ASX01, ASX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]