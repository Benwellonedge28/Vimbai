# migration failure

**Batch 077 implementation handoff reconciliation.** Require exact migration plan receipts, isolated restore, and writer fences before considering shared state safe. See [operation contracts](../../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Readiness uses frozen app/backend/artifact evidence; database conformance or prior artifact alone does not prove semantic import and cutover. See [operation contracts](../../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1925) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Keep original source and staged target separately; verify persisted migration phase and owner evidence before choosing response

## Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Partial target cannot replace active source; unknown phase stops further writes

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Batch 102 readiness rider: Checkpoint and schema rollback

[Review scope](../../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Migration owner retains committed chunk identities and prior cut; reader rollback distinct from DDL rollback.

**Typed input and preconditions:** MigrationOpId, ChunkDigest, OriginalCut, TargetReceipt, PostCutChanges.

**Required result:** Resume sealed verified chunks using original identity; prefer compatible hold/roll-forward for post-cut data.

**Failure/no-effect boundary:** Unknown completion cannot lead to fresh destructive actions or archive overwrite.

**Acceptance cases (NotRun):**

- B102-16-A: Chunk commits but acknowledgement lost; original witness resolved.
- B102-16-B: Older prefix readable but new durable data incompatible with old writer; keep read-only hold.
