# File companion: compose.test.yaml

**Exact source:** [infrastructure/compose/compose.test.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/compose/compose.test.yaml)

**Git blob:** `e785d2c7689755688f5be0e733dc0a875548f9e7` · 836 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Capture the backend actually exercised

[Review scope](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `e785d2c7689755688f5be0e733dc0a875548f9e7`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Test environment owner

**Typed input and preconditions:** Pinned test override places Neo4j behind with-database profile, sets file store and worker once..

**Required result:** Require isolated synthetic project and validate rendered profile, actual file exercises and separately run DB qualification.

**Failure/no-effect boundary:** No silent inherited production settings; file smoke success does not certify database workloads.

**Acceptance cases (NotRun):**

- B108-06-A: Without with-database profile assert no database fixture ran and file fixture did.
- B108-06-B: Worker once returns success, but absent observed job result remains NotVerified.


## Implementation upgrade

Database compatibility profile is explicit and default omission is not successful database readiness.

## Proposed acceptance (NotRun)

Render with and without with-database, compare selected services, and mark required DB fixture NotRun in the omitted variant.
