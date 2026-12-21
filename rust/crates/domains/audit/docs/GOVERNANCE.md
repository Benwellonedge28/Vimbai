# Governance

**Contract:** TRUST3-AU-07 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4110](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4110). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Bind proposal, segregation of duties, policy revision, expected object revision and approval scope. Recheck at activation and retain owner decision.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

StaleGovernanceApproval prevents activation.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-07-A1)

Change approval policy after review; original approval no longer activates proposal.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns audit roles and decision approval.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:76` (`pub fn create_engagement(`): The audit domain has an explicit engagement create entry point separate from report generation.

Revision 54 source observation at 2187ba166dcc (blob c12c9e71b8d369f2c7e6014673146ebf9e7d313d): The design separates Audit governance from fieldwork.
Proposed protected behavior: Record assignment and decision grants independently; require disjoint reviewer/author for protected issue according to named policy revision.

Reconciliation rule: Retain engagement mandate reference and reviewed edition as independent record links, and do not infer external governance acceptance from engagement creation.

# Integration

```text
authorized scoped source evidence
   ↓
audit roles and decision approval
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

File-specific proposed acceptance (NotRun): Mock engagement E1 saved with mandate reference M1 but no independent governance review record; show engagement existence and unresolved governance review.

Proposed acceptance IDs ASX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]