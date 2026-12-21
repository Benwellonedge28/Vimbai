# Verification

**Contract:** TRUST4-AU-19 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4154](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4154). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Verify exact preserved bytes, concern-specific owner receipts, policy edition and release disposition. Distinguish procedure outcome from fixture outcome.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

VerificationClaimUnsupported when owner evidence is missing.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-19-A1)

Signed report with absent reviewed basis can pass byte integrity only and does not verify substantive opinion.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns verification disposition and checks.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:267` (`pub fn audit_report(`): The report entry point summarizes engagement findings rather than accepting independent evidence checks.

Revision 54 source observation at 2187ba166dcc (blob 3f617fa9639b3825a2bada898e678dd6d7a12ed3): The design separates verification from the evidence itself.
Proposed protected behavior: Publish typed results for scope, individual digests, signer trust and coverage independently; a valid prefix is incomplete rather than a successful boolean.

Reconciliation rule: A verification result must retain each checked record identity and its outcome separately from the report summary fields.

# Integration

```text
authorized scoped source evidence
   ↓
verification disposition and checks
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

File-specific proposed acceptance (NotRun): Use two report evidence references of which one has a mock check result and another remains unexamined; display incomplete verification even if aggregate finding count is zero.

Proposed acceptance IDs ASX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]