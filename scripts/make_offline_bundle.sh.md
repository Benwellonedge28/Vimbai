# File companion: make_offline_bundle.sh

**Exact source:** [scripts/make_offline_bundle.sh](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/scripts/make_offline_bundle.sh)

**Git blob:** `53c6c1ecf60c98d5848aba84fee94b8c77008395` · 1577 bytes · mode `100755`

**Profile and scope:** Operator script. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Batch 108 readiness rider: Prove sealed offline install independently of packaging

[Review scope](../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `53c6c1ecf60c98d5848aba84fee94b8c77008395`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Build owner and offline runtime steward

**Typed input and preconditions:** Pinned script builds a release local binary and copies it with README; no explicit locked build flag..

**Required result:** Qualified bundle binds binary digest, supported target, dependency/toolchain evidence and README to manifest; verify on isolated destination with networking unavailable.

**Failure/no-effect boundary:** Bundle printed ready is not independent portable install or restore proof. No mixing user data into installation artifact.

**Acceptance cases (NotRun):**

- B108-08-A: On matching offline test host perform synthetic startup, local save and cold readback.
- B108-08-B: Wrong architecture fails installation qualification even though unpack succeeds.
