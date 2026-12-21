# File companion: Dockerfile.gateway

**Exact source:** [infrastructure/docker/Dockerfile.gateway](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/docker/Dockerfile.gateway)

**Git blob:** `691165cadcd1cb087df68df9d0edfbb3dfdd8691` · 929 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Bind routing catalog to packaged gateway

[Review scope](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `691165cadcd1cb087df68df9d0edfbb3dfdd8691`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Gateway build owner; release verifies deployed image

**Typed input and preconditions:** Pinned multi-stage Go image builds with version arg, copies config and runs as gateway user..

**Required result:** Match displayed version, binary identity, routing catalog digest, runtime UID and output image digest. Test read-only route behavior against same artifact.

**Failure/no-effect boundary:** Version label or healthy process is not route catalog match or evidence of ledger authority.

**Acceptance cases (NotRun):**

- B108-02-A: Same version label rebuilt with differing catalog yields different candidate evidence.
- B108-02-B: Expected non-root gateway and exact catalog qualify in isolated test; healthy mismatched catalog does not.


## Implementation upgrade

Gateway executable and config are explicit separate runtime artifacts required by declared image contract.

## Proposed acceptance (NotRun)

Use inert Dockerfile fixture to enumerate binary and configuration outputs and confirm entrypoint matches binary; removing config causes static contract failure.


---

## Candidate 106: canonical companion reconciliation

# Ownership

This file owns gateway image build boundary.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/infrastructure/docker/Dockerfile.gateway#L18): The image recipe names configuration as a separate build output from the binary; image identity and actual configuration identity require independent evidence.

Revision 50 source observation at 2187ba166dcc (blob 691165cadcd1cb087df68df9d0edfbb3dfdd8691): Gateway image has a dedicated Dockerfile.
Proposed readiness behavior: Pin toolchain and lock input and test route/metrics evidence in the built artifact with intended startup config.

# Integration

```text
qualified release inputs and intended environment
   ↓
gateway image build boundary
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

File-specific proposed acceptance (NotRun): In a static fake artifact inventory the gateway binary is present but config is missing; require incomplete assembly and no claim of gateway service readiness.

Proposed acceptance IDs DR02, DR04, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
