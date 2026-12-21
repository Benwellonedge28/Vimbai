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


---

## Candidate 105: canonical companion reconciliation

# Ownership

This file owns the named automation workflow’s triggers, inputs, outputs and evidence gates in [`.github/workflows/docker-publish.yml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/docker-publish.yml). Start at the pinned review anchor **name**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own product semantics or approve releases merely because a job succeeds.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/.github/workflows/docker-publish.yml#L36): Image publishing plan is inventory evidence, not successful build or published digest; each planned image has its own result.

Revision 50 source observation at 2187ba166dcc (blob 68b04fcaf990f6b3674bfa24bed9d976c7d8bfc1): Image workflow plans a matrix and builds each image.

Proposed readiness behavior: Require expected role/platform digest list and default-deny unrelated tags; publishing alone cannot prove runtime admission.

Revision 44 source observation at 2187ba166dcc (blob 68b04fcaf990f6b3674bfa24bed9d976c7d8bfc1): Workflow plans images, builds matrix entries and publishes tags including latest.

Proposed protected behavior: Use immutable image digest as qualification key; no alias or passing matrix alone proves backend behavior.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

# Integration

```text
provider input or owner evidence
   ↓
.github/workflows/docker-publish.yml
   ↓
qualified view or downstream adapter
```

# Scalability

No semantic limit is imposed on provider result size or supported workload cardinality by this design. Existing limits remain visible compatibility behavior; meter window, output, and retry work explicitly and report a capacity or incomplete outcome.

# Determinism

Pin action revisions, matrix, artifact and environment. Separate skipped, failed and passed checks.

# Resource safety

Bound job concurrency, artifact retention and credentials; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Distinguish unavailable provider, unsupported shape, incomplete data and an explicit refusal.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Encode scoped stable identity, stage and schema revision, source cut and receipt separately. Never substitute a default value for missing evidence.

Preserve versioned workflow input/output names and artifact digests; never export credentials or secret logs.

# Testing

File-specific proposed acceptance (NotRun): Synthetic plan with gateway and rust image, one digest received and other pending; preserve both independent outcomes.

Proposed acceptance IDs DR02, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR03, SR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Validate job dependencies and required-check coverage; verify conditional or skipped jobs do not qualify deployment. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned canonical companion retained verbatim above.]


---

# F0006 · .github/workflows/docker-publish.yml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/docker-publish.yml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/docs/trust-ci/workflows/docker-publish.yml.md)

Source Git blob: 68b04fcaf990f6b3674bfa24bed9d976c7d8bfc1. Companion SHA-256: 9e780d7c429f39e0e66dc3397d67dcaabf553407da768c6597a0aa5d67638aaa.

Review type: workflow. Static source verified; runtime NotRun.

### Review anchors

- [name, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/docker-publish.yml#L1)
- [on, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/docker-publish.yml#L14)
- [jobs, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/docker-publish.yml#L34)

### Implementation boundary

**Preserve:** Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Compare triggers, permission scope and required check identity in the evaluated base/candidate configuration. Record executed job and exact event and artifact. A YAML declaration and a skipped step are not coverage.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
