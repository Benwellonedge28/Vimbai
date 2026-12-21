# Remediation

**Contract:** TRUST3-AU-21 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4133](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4133). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Specify owner, deadline, action and retest criteria. Record reported completion separately; close only after independently reviewed matching retest.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

RemediationVerificationMissing keeps finding open.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-21-A1)

Action owner declares completion but retest fails; finding stays open and both facts are retained.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns remediation reporting and independent closure.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob d44c719fdc8316b7a03fba65756f9fdb41d60410): The design separates audit findings from operational remediation.
Proposed protected behavior: Record owner report, independent retest and closure as separate revisions; audit closure doesn't mutate underlying operational controls.

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:249` (`finding["status"] = json!("remediated");`): The current remediation route can set a finding status to remediated.

Reconciliation rule: Preserve a requested remediation state separately from the independently observed corrective evidence and reviewer conclusion.

# Integration

```text
authorized scoped source evidence
   ↓
remediation reporting and independent closure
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

File-specific proposed acceptance (NotRun): Give F1 an administrative remediation request without reviewer evidence; show request and unresolved review, never verified closure.

Proposed acceptance IDs ASX06, ASX07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
