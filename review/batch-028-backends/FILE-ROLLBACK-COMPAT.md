# FILE-ROLLBACK-COMPAT: Explicit file storage

**Status:** Proposed / NotRun. Qualification applies only to capabilities supported and independently observed for the explicit file profile.

## Comparison

Test reverse selection only when newly admitted writes and current retention/access fences remain representable.

## Required independent evidence

Verify old reader accepts all required current semantics and cannot resurrect disabled state; otherwise retain forward repair.

Use only isolated synthetic fixtures. Compare control and contrast under the same pinned candidate, backend revision, driver/config identity, policy revision and admitted source cut. Retain original operation identity for uncertain effects. Mark unavailable mandatory evidence Blocked or NotRun; an unsupported optional capability is permitted only when the release does not advertise it.

## Pinned source context

[shared_rows_on_disk.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/shared_rows_on_disk.rs) (blob `bea5a7d4f090c82dfa554a5470961e2d40145613`). These references do not certify the provider or this case. See [the source observations](../BATCH-028-SOURCE-EVIDENCE.md) for proven scope.
