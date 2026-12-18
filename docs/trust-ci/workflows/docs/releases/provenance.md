# provenance

**Batch 077 implementation handoff reconciliation.** Bind artifact digest, source, dependency inputs, build config, target and workflow/run attempt in verifiable quality receipts. See [operation contracts](../../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1915) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Track build origin, producer, lock snapshot and artifact digests from build through release

## Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Identical display labels but distinct producer run are not interchangeable

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Batch 102 readiness rider: Per-platform composite identity

[Review scope](../../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Build owner records index and its supported platform members; environment owner verifies actual runtime.

**Typed input and preconditions:** ArtifactIndexDigest, PlatformDigest, BuildRunId, ProvenanceReceipt.

**Required result:** Qualify exact members tested for their own platform, and promote only those verified bits.

**Failure/no-effect boundary:** Same manifest label, mutable tag or reprovisioning cannot replace platform digest evidence.

**Acceptance cases (NotRun):**

- B102-02-A: Retag same digest without rebuilding, exact identity retained.
- B102-02-B: One platform changes while aggregate label is stable; only known members retain previous evidence for their unchanged requirement scope.
