# Recovery model

**Contract:** TRUST4-AU-13 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4149](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4149). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Verify durable receipts, evidence continuity, custody and opinion links before serving a restored engagement as qualified. Resolve uncertain effects under original identity.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

RecoveryCoverageIncomplete blocks verified projection.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-13-A1)

Restore opinion without evidence anchor; no verified issued view is available.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns audit restart and receipt resolution.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:272` (`pub fn version_history(`): The compliance module exposes a version-history read operation against record identity.

Revision 54 source observation at 2187ba166dcc (blob 88d6fe89805a0fd460099655c551dac11f36fcb0): The design differentiates audit recovery from normal authoring.
Proposed protected behavior: Recover operation status from authoritative receipts or pending obligations, ensure no duplicate issue, and resume only under a current scoped lease.

Reconciliation rule: Recovered audit review metadata distinguishes previously observed editions from newly observed current edition, keeping unresolved references visible rather than automatically substituting versions.

# Integration

```text
authorized scoped source evidence
   ↓
audit restart and receipt resolution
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

File-specific proposed acceptance (NotRun): Read synthetic restored history containing known revision one and missing revision two; show prior identity and unresolved review of revision two, not fabricated recovery completion.

Proposed acceptance IDs ASX05, ASX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]