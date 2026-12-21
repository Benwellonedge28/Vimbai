# Federation model

**Contract:** TRUST4-AU-12 · **Owner lane:** Audit · **Status:** Proposed; runtime verification NotRun.

**Source:** [110. Documentation structure, line 4148](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4148). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Accept remote assertion only under configured issuer, audience, purpose, cut and verification grade. Keep local review separate.

## Authority and compatibility

Audit owns assurance and evidence review; source domains own evidence facts and Ledger Core owns financial effects.

Preserve exact historical evidence and issued outcomes; revisions produce governed successors.

## Failure and recovery contract

FederatedTrustUnqualified withholds admission and existence hints.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-AU-12-A1)

Valid signature with wrong tenant audience is not admitted.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns federated workpaper and evidence intake.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/compliance.rs:291` (`pub fn lineage(`): The compliance module exposes reference lineage separately from stored event retrieval.

Revision 54 source observation at 2187ba166dcc (blob 0e5cf97f3d0210f1da8dec866d6153879ba7785a): The design describes federation independently of local ownership.
Proposed protected behavior: Exchange scoped attestations with issuing authority and valid time; a remote transport ACK proves neither independent verification nor completeness.

Reconciliation rule: Federated evidence listings preserve producer and source reference identity, and relationship evidence remains independent of matching names.

# Integration

```text
authorized scoped source evidence
   ↓
federated workpaper and evidence intake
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

File-specific proposed acceptance (NotRun): Mock two producer lineage references both labelled E1 with distinct producer IDs; keep separate origins and do not infer a cross-owner relationship.

Proposed acceptance IDs ASX03, ASX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]