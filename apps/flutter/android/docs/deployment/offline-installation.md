# offline installation

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 67\. Documentation](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/android/ANDROID-DESIGN.md#L2123) · Git blob 87cd89902731198b5b6783dd5bf4f1a1db9aa847. [Reconciled master](../../ANDROID-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Use only externally verified immutable release artifact/signature and current compatibility evidence for a deliberately offline installation.

## Existing behavior and boundary

The pinned Flutter test classifies missing remote engine as OfflineException. That observation does not prove an Android local writer is available. Qualify any new local profile independently without altering remote-only behavior or promoting saved drafts to committed records. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/apps/flutter/test/features/books/book_sync_offline_test.dart#L49).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

No network fallback or stale-copy substitution. With checksum mismatch retain unsupported disposition and no installation recommendation.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.
