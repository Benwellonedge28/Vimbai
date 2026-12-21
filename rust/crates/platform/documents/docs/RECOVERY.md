# Documents recovery and custody

**Proposed design; NotRun.** Required by [Documents master §58](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2086-L2114). Retain existing document behavior and recovery ownership. This contract defines what Documents must observe; the qualified storage and Books/recovery owners perform protected restore.

Before restore record exact tenant/Book, independently verified cut, document inventory and versions, content reference/digest and approved key/custody scope. Stage to an authorized inactive target; reconcile before applying or allowing live effects. Do not treat extracted bytes, valid archive header or successful read of one document as proof that every referenced revision is recoverable.

| Condition | Required owner evidence | Documents behavior |
|---|---|---|
| Draft write stopped before durable effect | Authoritative owner state shows no progressed attempt or confirmed old revision | Permit an authorized new action only after scope and effect are known. |
| Commit possibly succeeded; reply lost | Exact original request identity and verified owner disposition | Keep unresolved state until checked; no duplicate write, approval, receipt or delivery. |
| Restart after known committed revision | Verified version and payload custody, metadata and projection constraints restored separately | Reopen only established version and required authorized projections. |
| Incomplete/mixed cut, missing content or mismatched key | Inactive target and exact missing proof | Stop activation; preserve original state, don't fabricate completeness or fall back to a different scope. |
| Retention/hold or changed policy | Valid historical and current release evidence under its own rules | Recover protected historical records without automatically making them public or deleting them. |

Run restore rehearsal on a qualified isolated target, checking exact version counts, contents, current privacy/authorization and unable-to-restore records. Record actual recovery duration and verified unavailable data against approved profile objectives, not estimated confidence. Keep copy completion, restore verification and live promotion distinct.

**Acceptance:** verify that restore of an older cut cannot overwrite a newer verified active revision or disclose a revoked document. Recover a completed authorized export without retransmitting it. Compare independent expected cuts and preserve missing-custody evidence; tests remain unrun.


# Ownership

This file owns document restore and verification.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Revision 64 source observation at 2187ba166dcc (blob f00c01cecaa503543898903c2587c5efc113d0e7): The pinned Documents design places this topic in its own owner document.

Proposed qualified behavior: Read persisted receipt and verified artifact digest after failure; started/external ACK/committed are separate, no duplicate submission.

Revision 43 source observation at 2187ba166dcc (blob f00c01cecaa503543898903c2587c5efc113d0e7): Restore is addressed separately from CRUD and retention design.
Proposed protected behavior: Read back actual bytes and derivative lineage under isolated authority, honor deletion tombstones and do not activate restored permissions.

Observed pinned source `rust/crates/platform/documents/src/documents.rs:250` (`pub fn document_held(`): A persisted document metadata record can be retrieved by the existing exact document ID.

Reconciliation rule: Recovery read-side record distinguishes recovered metadata identity and independently verified artifact availability; neither establishes the other.

# Integration

```text
authorized source evidence and policy cut
   ↓
document restore and verification
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible documents, frames or scoped records. Apply explicit decoded-byte, processing and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Synthetic record D is recovered with metadata intact but unavailable bytes; display metadata restored and artifact evidence unavailable.

Proposed acceptance IDs DOX02, DOX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX05, DX06, DX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
