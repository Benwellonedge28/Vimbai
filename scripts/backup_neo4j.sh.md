# File companion: backup_neo4j.sh

**Exact source:** [scripts/backup_neo4j.sh](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/scripts/backup_neo4j.sh)

**Git blob:** `14d93c4b8beaaa2609c34e2948db28e038570960` · 1219 bytes · mode `100755`

**Profile and scope:** Operator script. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Batch 108 readiness rider: Bind actual archive bytes and backup mode

[Review scope](../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `14d93c4b8beaaa2609c34e2948db28e038570960`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Backup owner

**Typed input and preconditions:** Pinned script chooses admin dump or Cypher export based on tooling, then tars staged directory..

**Required result:** Record backup mode, compatible backend, scope and cut; check nonempty expected artifact, exact digest and isolated restore under matching mode.

**Failure/no-effect boundary:** Tar completion cannot claim recoverability; mode differences cannot be treated as interchangeable.

**Acceptance cases (NotRun):**

- B108-11-A: Valid admin dump readback plus isolated load proves tested scope only.
- B108-11-B: Runner created tar but scope artifact is absent: no restorable status.
