# File companion: calculation-api.yaml

**Exact source:** [infrastructure/kubernetes/base/calculation-api.yaml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/kubernetes/base/calculation-api.yaml)

**Git blob:** `a17a9d90f587be75434115002b1151a4a8f67321` · 1301 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Verify actual selected datastore path

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `a17a9d90f587be75434115002b1151a4a8f67321`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Engine and runtime owners

**Typed input and preconditions:** Pinned API uses 8099 and references Postgres secret; exact rendered digest and expected backend..

**Required result:** Qualify calculator and record-capable service separately with selected datastore and synthetic staged write/readback evidence.

**Failure/no-effect boundary:** Secret presence, process health and pure calculation success do not prove record persistence.

**Acceptance cases (NotRun):**

- B108-23-A: Calculator responds but store unavailable: persistence capability Blocked.
- B108-23-B: Matching staged datastore proves fixture round-trip on selected backend only.


## Implementation upgrade

Manifest presence and Service registration do not establish availability of independent calculation dependency.

## Proposed acceptance (NotRun)

Render Deployment and Service and compare their declared label bindings; a missing observation of executable readiness stays unknown rather than green.
