# File companion: preflight.sh

**Exact source:** [scripts/preflight.sh](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/scripts/preflight.sh)

**Git blob:** `af0cd737aef37db6bdd5a8c52ba38a5a16e74266` · 5807 bytes · mode `100755`

**Profile and scope:** Operator script. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Batch 108 readiness rider: Represent skips and tools explicitly

[Review scope](../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `af0cd737aef37db6bdd5a8c52ba38a5a16e74266`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** CI and developer preflight owners

**Typed input and preconditions:** Pinned script builds local and sync binaries, may start local Postgres and can skip optional missing tools..

**Required result:** Record per-lane input digest, desired/native lane, execution signal, skip reason and outcome. Dev overall result remains compatible with informative skip.

**Failure/no-effect boundary:** A binary build, missing Go/Flutter tool or skipped Postgres suite cannot count as pass for its lane.

**Acceptance cases (NotRun):**

- B108-10-A: No Postgres runner yields NotRun for deployment-store tests.
- B108-10-B: Matching candidate and database with executed cases permit that lane only, not mobile or gateway qualification.
