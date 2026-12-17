# File companion: Dockerfile.rust

**Exact source:** [infrastructure/docker/Dockerfile.rust](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/docker/Dockerfile.rust)

**Git blob:** `1ecd8a76cf8360be0b9486fe54afca73aa18c285` · 2177 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Qualify exact package and runtime binary

[Review scope](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `1ecd8a76cf8360be0b9486fe54afca73aa18c285`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Build owns immutable image; runtime owns service readiness

**Typed input and preconditions:** Source, Cargo.lock, external embedded route-catalog digest, target and Package/Bin tuple; pinned build uses repository-root context and cargo --locked.

**Required result:** Publish per-binary provenance with builder/runtime material digests; validate tuple and intended runtime contract. Worker health uses its own non-HTTP evidence.

**Failure/no-effect boundary:** Compiled image or /health alone cannot prove database, worker or financial readiness.

**Acceptance cases (NotRun):**

- B108-01-A: Sync candidate must bind exact route-catalog digest in its build evidence.
- B108-01-B: Worker without HTTP listener remains qualified only if synthetic worker execution succeeds independently.
