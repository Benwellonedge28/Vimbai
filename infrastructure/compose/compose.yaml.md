# File companion: compose.yaml

**Exact source:** [infrastructure/compose/compose.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/compose/compose.yaml)

**Git blob:** `e59065ccc3fca44156cbeab43f2bceb701d0c78f` · 3940 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Record composed runtime and actual storage provider

[Review scope](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e59065ccc3fca44156cbeab43f2bceb701d0c78f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Local/test deployment operator

**Typed input and preconditions:** Pinned base defines engine, gateway, worker, sync and Neo4j; dev credentials are defaults; worker HTTP health disabled..

**Required result:** Canonical expanded config, selected provider and binary identities must match intended profile; explicit production-like profile uses authorized environment settings only.

**Failure/no-effect boundary:** Process health and Compose render do not certify storage, jobs or production configuration.

**Acceptance cases (NotRun):**

- B108-04-A: Engine health stays up with unavailable provider: storage verification reports failure independently.
- B108-04-B: Matching launched four app roles with one unready dependency remains partial and not qualified.


## Implementation upgrade

Optional Flutter web profile and service startup health are separate from qualified persistent-store capability.

## Proposed acceptance (NotRun)

Compare default and web-profile rendered service sets; missing health evidence remains unknown and no service is launched.
