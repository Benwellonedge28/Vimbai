# rollback

**Batch 077 implementation handoff reconciliation.** A healthy pod list or legacy tag is not a safe rollback proof; require pinned prior digest, current schema and R2-written-data compatibility. See [operation contracts](../../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1924) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Verify prior artifact against current data/schema and approvals before traffic rollback; preserve domain effects

## Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Incompatible prior reader stops rollback despite artifact availability

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Batch 102 readiness rider: Restore routing without rewinding records

[Review scope](../../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Recovery owner fences writers and proves candidate compatible with actual persisted data.

**Typed input and preconditions:** PriorArtifactDigest, ActiveSchema, OldReaderProof, PostCutReceipts, WriterFence.

**Required result:** Restore only proven compatible route; retention of durable effects mandatory.

**Failure/no-effect boundary:** Unknown in-flight writes or incompatible old writer => hold or roll forward.

**Acceptance cases (NotRun):**

- B102-20-A: Old reader sees post-cut records correctly; revert routing without journal changes.
- B102-20-B: Older writer rejects expanded schema; stay fenced rather than restore prior snapshot.
