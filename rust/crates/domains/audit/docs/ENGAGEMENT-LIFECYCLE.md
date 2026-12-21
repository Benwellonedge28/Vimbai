# ENGAGEMENT LIFECYCLE

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Proposed, planned, executing, reviewed and issued states are logical roles requiring exact expected revision and current authority. Issuance pins reviewed evidence and material exceptions; reopening preserves the original.

## Acceptance and refusal

A new plan revision invalidates its old approval. A conflicted reviewer cannot satisfy independence. Lost issuance reply resolves original result.


# Ownership

This file owns engagement transitions and durable review gates.

# Does not own

This file does not own execution in neighboring domains, external certification or publication authorization.

# Invariants

Revision 54 source observation at 2187ba166dcc (blob 6c50224780708ba99f40dbb4c809228d910e860d): The lifecycle design names audit stages separately from evidence.

Proposed protected behavior: Send expected revision with each guarded transition; approval or completion cannot substitute for issuance; record pause and limitation as separate facts.

Revision 27 source observation at 2187ba166dcc (blob 6c50224780708ba99f40dbb4c809228d910e860d): The pinned engagement route supports planned, in-progress, completed and cancelled records.
Proposed protected behavior: Keep compatibility lifecycle names; protected completion checks required procedures, exception dispositions and independent reviewer authorization at commit. Cancellation retains collected evidence under policy without marking the engagement complete.

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:152` (`pub fn move_engagement(`): The engagement service has an explicit move operation on its held engagement record.

Reconciliation rule: Bind lifecycle transitions to predecessor revision and retain the exact prior phase and dates in history.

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

Bind expected engagement revision and disposition identity; amendment supersedes an edition without overwriting the earlier opinion.

# Testing

File-specific proposed acceptance (NotRun): Move synthetic engagement E1 from planned to active and replay original operation; expect one transition and preserved prior phase.

Proposed acceptance IDs ASX04, ASX05 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs AU03, AU04, AU11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
