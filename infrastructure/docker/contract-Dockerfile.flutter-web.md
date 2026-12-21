# File companion: Dockerfile.flutter-web

**Exact source:** [infrastructure/docker/Dockerfile.flutter-web](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/infrastructure/docker/Dockerfile.flutter-web)

**Git blob:** `eb9b861dfe6dc48f3b4cb0c146928bfd7d2aaa51` · 923 bytes · mode `100644`

**Profile and scope:** Deployment/build. Scope applies to this pinned file only. [Implementation profiles](../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](../../docs/trust-ci/workflows/WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Test SPA artifact separately from web health

[Review scope](../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `eb9b861dfe6dc48f3b4cb0c146928bfd7d2aaa51`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Web build owner

**Typed input and preconditions:** Pinned build executes Flutter web release and Nginx serves fallback index plus /health..

**Required result:** Record lockfile, toolchain and web output digest; verify actual root and deep-link SPA behavior against deployed artifact and correct configured runtime.

**Failure/no-effect boundary:** Nginx return 200 does not prove JS assets, profile or API compatibility.

**Acceptance cases (NotRun):**

- B108-03-A: Deep link loads correct shell and every referenced asset from candidate digest.
- B108-03-B: Health 200 but missing referenced application asset prevents web readiness.


## Implementation upgrade

Runtime image consumes the staged web output, not the builder workspace or a provider readiness claim.

## Proposed acceptance (NotRun)

Static multi-stage fixture verifies exact web artifact copy and destination; a missing producer directory fails design validation without building.


---

## Candidate 106: canonical companion reconciliation

# Ownership

This file owns web client image build.

# Does not own

This file does not own Book permission, journal approval or settlement.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/infrastructure/docker/Dockerfile.flutter-web#L16): The existing image recipe copies generated web assets into the runtime image; successful asset build differs from independently verified runtime artifact and health evidence.

Revision 50 source observation at 2187ba166dcc (blob eb9b861dfe6dc48f3b4cb0c146928bfd7d2aaa51): Flutter web builds independently of Go and Rust services.
Proposed readiness behavior: Bind compatible API generation and cache invalidation; client rollout must not falsely approve a durable offline writer upgrade.

# Integration

```text
qualified release inputs and intended environment
   ↓
web client image build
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

File-specific proposed acceptance (NotRun): A synthetic build report provides asset digest A but runtime image digest and smoke result are absent; report assets built while runtime qualification remains NotRun.

Proposed acceptance IDs DR02, DR07, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
