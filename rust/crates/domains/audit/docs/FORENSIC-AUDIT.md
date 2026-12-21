# Forensic audit

**Contract:** TRUST3-AU-17 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4129](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4129). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Admit case scope, preserve originals with custody references, record competing interpretations separately from observations and publish reviewed claims only.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

CaseScopeDenied prevents acquisition or disclosure.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-17-A1)

Query evidence from unrelated Book; no payload or presence is returned.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns governed forensic evidence review.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:30` (`pub const AUDIT_TYPES: &[&str] = &["tax", "forensic", "it", "operational"];`): The shipped engagement categorizes forensic as one of four audit types; the category alone is not a reviewed evidence claim.

Revision 54 source observation at 2187ba166dcc (blob 33624e31fdcb87a383d1981caa03bbce14e28b8d): The companion restricts acquisition to admitted case scope and protects originals.
Proposed protected behavior: Keep read-only acquisition manifests and alternate interpretations; scrub denial metadata and keep redacted derivatives separate from digests of originals.

Reconciliation rule: Preserve category metadata independently of evidentiary review. A forensic engagement begins as an administrative case record, and conclusions need separately supplied reviewed claim references rather than inheriting validity from category.

# Integration

```text
authorized scoped source evidence
   ↓
governed forensic evidence review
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

File-specific proposed acceptance (NotRun): Create synthetic case F with forensic category and no reviewed claim references. It remains a case record; attaching an independently supplied reviewed claim C adds a distinct reference without changing F's category.

Proposed acceptance IDs ASX03, ASX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]