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
