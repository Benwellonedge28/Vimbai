# File companion: docker-publish.yml

**Exact source:** [.github/workflows/docker-publish.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/docker-publish.yml)

**Git blob:** `68b04fcaf990f6b3674bfa24bed9d976c7d8bfc1` · 6252 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Bind published image to tested candidate

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `68b04fcaf990f6b3674bfa24bed9d976c7d8bfc1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Container Build

**Typed input and preconditions:** Pinned selects Rust image matrix and a separately conditional gateway job..

**Required result:** Map intended component/platform to immutable published image digest and observed qualification. Report planned omissions explicitly.

**Failure/no-effect boundary:** Tag or subset cannot assert bundle readiness.

**Acceptance cases (NotRun):**

- B108-18-A: Only gateway planned leaves Rust components unqualified.
- B108-18-B: Reused tag with new digest requires rerunning relevant gates.
