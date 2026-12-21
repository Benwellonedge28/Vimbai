# Independence

**Contract:** TRUST3-AU-08 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4111](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4111). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Record relationships, applicable assessment rules, unresolved conflicts and safeguards before accepting assignment. Reevaluate at issuance.

## Authority and compatibility

Audit owns engagements, findings and assurance opinions. Source domains keep their evidence, permissions and transaction authority. A published audit claim must cite the exact reviewed input revisions.

Preserve issued outcomes, working paper revisions, and source references. An amendment produces a successor, never a historical rewrite.

## Failure and recovery contract

IndependenceUnresolved blocks issuance requiring independence.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-AU-08-A1)

Reviewer declares conflict after assessment; opinion waits for independently resolved assignment.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns reviewer eligibility attestation.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:127` (`pub fn list_engagements(`): The module exposes records for engagements through a distinct list operation.

Revision 54 source observation at 2187ba166dcc (blob 957d54ebe9519d2e45823761273e880c8fc0c912): The companion explicitly reevaluates relationships and safeguards at issue time.
Proposed protected behavior: Bind the attestation to actor, engagement, policy generation and expiry; new conflict invalidates pending issue at commit barrier without rewriting old edition.

Reconciliation rule: Audit engagement identity and reviewer relationship declarations remain separate from independently qualified independence review; display the declaration's edition.

# Integration

```text
authorized scoped source evidence
   ↓
reviewer eligibility attestation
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

File-specific proposed acceptance (NotRun): Two synthetic engagements share the same reviewer display label but reference distinct declaration IDs; only one has review evidence and other remains unresolved.

Proposed acceptance IDs ASX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]