# File companion: compose.dev.yaml

**Exact source:** [infrastructure/compose/compose.dev.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/compose/compose.dev.yaml)

**Git blob:** `e8eecc5666f21a9ecab835882865503323d5d676` · 785 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Verify per-service mounted data and local exposure

[Review scope](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e8eecc5666f21a9ecab835882865503323d5d676`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Developer environment owner

**Typed input and preconditions:** Pinned development variant publishes ports and creates separate engine/sync volume definitions..

**Required result:** Preserve separate persistence and delimited endpoint bindings, record selected provider and ownership for each instance; keep development configuration out of managed release.

**Failure/no-effect boundary:** Shared filename in separate volumes does not mean replicated state or equal backend.

**Acceptance cases (NotRun):**

- B108-05-A: Write an admitted synthetic fixture in engine, cold restart and verify engine data.
- B108-05-B: Identical mount path in sync does not expose engine's row when using separate local volumes.


## Implementation upgrade

Developer volume overrides are profile-local and do not establish a fresh durable target.

## Proposed acceptance (NotRun)

Merge inert development and base inputs; compare service mounts and volume identities, asserting unchanged base output and no runtime start.
