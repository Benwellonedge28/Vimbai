# staging

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 75. Expanded nested documentation structure](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/WORKFLOWS-DESIGN.md#L1919) · Git blob e02ac5c90345f3a8b3191e0272b63d48482ba996. [Reconciled master](../../WORKFLOWS-DESIGN.md) · [Implementation and non-regression gates](../../../../../review/BATCH-040-IMPLEMENTATION-GATES.md).

## Required behavior

Deploy exact approved staging candidate and gather scoped post-deployment evidence; separate staging from production approval

## Existing behavior and boundary

Pinned production CD contains a deployment skip when kubeconfig is absent. A non-failing run under such a branch is not a rollout, nor proof of candidate provenance or a rollback qualification. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml#L61).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Staging success does not authorize production; actual staging digest mismatch stops

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


## Batch 102 readiness rider: Staging evidence not production inheritance

[Review scope](../../../../../review/BATCH-102-RELEASE-RECOVERY-PACKET.md). Existing design and scoped repository observations reconciled in this release packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Staging qualifies its actual scope, configuration and exact artifact.

**Typed input and preconditions:** StageScope, ArtifactDigest, StageSchemaRev, RuntimeReceipts.

**Required result:** Retain independently observed stage evidence tied to exact digest and compatible environment.

**Failure/no-effect boundary:** Different production config or schema needs its own owner proof.

**Acceptance cases (NotRun):**

- B102-14-A: Staging import plus runtime exact-cents witness qualifies staging only.
- B102-14-B: Same image but different schema/read mode: production hold.
