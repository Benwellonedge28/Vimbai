# File companion: restore_neo4j.sh

**Exact source:** [scripts/restore_neo4j.sh](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/scripts/restore_neo4j.sh)

**Git blob:** `ed6f4744ddca734836ca3121d2a4894db0f6b86c` · 1153 bytes · mode `100755`

**Profile and scope:** Operator script. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Batch 108 readiness rider: Require actual isolated restoration evidence

[Review scope](../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `ed6f4744ddca734836ca3121d2a4894db0f6b86c`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Recovery owner

**Typed input and preconditions:** Pinned script chooses loader when available and can reach completion text when neither fits..

**Required result:** Qualified restore requires confirmed eligible loader, authenticated exact bundle and isolated target; verify actual readback and cut before marking restored.

**Failure/no-effect boundary:** No writes to active target from this design. Absent loader or incomplete readback fails closed regardless of stdout.

**Acceptance cases (NotRun):**

- B108-12-A: No supported loader means Blocked and target unchanged.
- B108-12-B: Mismatched persisted IDs after isolated load prevents qualification despite success output.
