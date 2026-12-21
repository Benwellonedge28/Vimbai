# Findings

**Contract:** TRUST3-AU-20 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4132](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4132). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Build versioned finding from criterion, condition, substantiated cause/effect and exact evidence. Preserve unverified drafts and require review before issue.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

FindingEvidenceIncomplete blocks publication as verified.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-20-A1)

Severe impact claimed without linked evidence remains draft rather than verified.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


# Ownership

This file owns finding, remediation and independent retest.

# Does not own

This file does not own execution in neighboring domains, external certification or publication authorization.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 741adb6ae0cdbeac7fbdf2268a1fdd089cd2a272): The design specifies findings distinct from source correction.

Proposed protected behavior: Key each finding by procedure result and finding ID; attach contradiction and severity revisions and preserve open findings after remediation is reported.

Revision 27 source observation at 2187ba166dcc (blob 741adb6ae0cdbeac7fbdf2268a1fdd089cd2a272): The existing remediation operation changes status without a distinct retest result.
Proposed protected behavior: Separate Open, RemediationReported, RetestPending and VerifiedClosed. Closure references original condition, approved corrective action and qualified test evidence from a different authorized role where the policy requires independence.

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:184` (`pub fn add_finding(`): The engagement owner exposes an add-finding function against a named engagement record.

Reconciliation rule: Bind finding identities to engagement and preserve separate severity, status and evidence reference fields.

# Integration

```text
authorized evidence owner
   ↓
scoped audit or compliance component
   ↓
authorized reviewer
```

# Scalability

No semantic limit is imposed on eligible population or record counts. Apply explicit per-scope resource budgets.

# Determinism

Freeze evidence cut and procedure versions and sort by stable identity.

# Resource safety

Use Safe Rust with bounded native concurrency. Remove staged copies only in accordance with retention policy.

# Errors

Distinguish invalid, incomplete, refused, conflict and unknown.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Keep before/after observation and reviewer decision append-only. Reopen by a new revision, never by deleting an adverse result.

# Testing

File-specific proposed acceptance (NotRun): Insert distinct finding IDs F1 and F2 with equal severity; query report and preserve count two with each evidence identity.

Proposed acceptance IDs ASX06, ASX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs AU03, AU08, AU11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
