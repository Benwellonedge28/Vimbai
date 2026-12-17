# recovery model

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 106\. Detailed architectural models](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/DATABASE-DESIGN.md#L3867) · Git blob 3e60708989f9e4723f9693ecc54dbff2e7c42c10. [Reconciled master](../../DATABASE-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Replay authoritative committed effects and reconcile uncertain original outcomes before scoped readiness

## Existing behavior and boundary

The pinned PostgreSQL compatibility fixture can skip when its database is unconfigured. A skipped fixture cannot qualify this provider, and existing storage profiles must remain distinct. Restoration is a separate data qualification gate. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/adapters/database/tests/postgres_store.rs#L379).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Required prefix gap blocks readiness and excludes speculative replay.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Batch 102 readiness rider: Actual bytes and consistent cut

[Review scope](../../../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Archive byte owner and storage authority verify complete cut and signed manifest.

**Typed input and preconditions:** BookCut, ArchiveObjectRef, CiphertextDigest, ExpectedLength, OwnerManifest.

**Required result:** Check actual immutable bytes and tenant scope against authoritative cut before restore trial.

**Failure/no-effect boundary:** Metadata digest cannot substitute archive verification; wrong-Book bundle refused.

**Acceptance cases (NotRun):**

- B102-17-A: Seal real archive bytes with correct digest and retained line counts.
- B102-17-B: Same metadata with missing body leaves backup unqualified.
