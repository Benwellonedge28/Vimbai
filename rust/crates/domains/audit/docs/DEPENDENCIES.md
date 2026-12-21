# Dependencies

**Contract:** TRUST3-AU-03 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4106](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4106). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Declare each provider port, supported editions, effects and mandatory versus optional capabilities. Check and freeze negotiated profile before procedure run.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

RequiredCapabilityUnavailable blocks dependent procedure only.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-03-A1)

Remove exact historical read capability: dependent procedure blocks; unrelated independent procedure remains available.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns audit dependency direction.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/Cargo.toml:11` (`vimbai_store = { path = "../../adapters/database" }`): The audit crate explicitly declares the database adapter as a dependency.

Revision 54 source observation at 2187ba166dcc (blob 6a7820b9a636d205d7dae03fabe11fda680518ca): The design defines crate dependencies.
Proposed protected behavior: Audit depends on typed read and evidence ports, not the behavior of a hardcoded consumer; no domain obtains accounting or authorization through Audit.

Reconciliation rule: Bind store read outcomes to their stated operation identity and population; the dependency boundary itself conveys no audit conclusion authority.

# Integration

```text
authorized scoped source evidence
   ↓
audit dependency direction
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

File-specific proposed acceptance (NotRun): Provide mock audit record read successfully with unavailable sample result; dependency wiring is available but assurance outcome remains unresolved.

Proposed acceptance IDs ASX12, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]