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


## Implementation upgrade

Runtime artifact path follows selected build binary and stable application entrypoint.

## Proposed acceptance (NotRun)

Statically bind two supported fake binary names to output path and ensure missing expected artifact does not masquerade as a successful build.


---

## Candidate 106: canonical companion reconciliation

# Ownership

This file owns Rust service image build.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/infrastructure/docker/Dockerfile.rust#L21): The Rust build recipe explicitly includes routing catalog input beyond the Rust directory; package/bin choice and catalog identity remain part of build provenance.

Revision 50 source observation at 2187ba166dcc (blob 1ecd8a76cf8360be0b9486fe54afca73aa18c285): Shared Rust Dockerfile is distinct from gateway and web images.
Proposed readiness behavior: Record selected binary/build target, runnable non-root profile and exact image digest; worker execution is not an HTTP probe by default.

# Integration

```text
qualified release inputs and intended environment
   ↓
Rust service image build
   ↓
operations and release evidence consumers
```

# Scalability

No semantic limit is imposed on eligible deployment profiles, versions or evidence. Enforce scoped resource budgets.

# Determinism

Freeze exact inputs, digest, configuration cut and readiness probe generation.

# Resource safety

Use bounded work; do not expose privileged telemetry or mutate active state from an unqualified check.

# Errors

Distinguish refused, failed, NotRun, unqualified and unknown outcome.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

# Testing

File-specific proposed acceptance (NotRun): Compare inert build plans with equal package and bin but different catalog digest; record distinct candidate evidence and require a fresh matching artifact verification.

Proposed acceptance IDs DR02, DR06, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
