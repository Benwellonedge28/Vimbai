# File companion: repo-management.yml

**Exact source:** [.github/workflows/repo-management.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/repo-management.yml)

**Git blob:** `efc72632ff679b39e05ff62efccc6ff0026823bd` · 1291 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 108 readiness rider: Separate routine advice from release gates

[Review scope](../../../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `efc72632ff679b39e05ff62efccc6ff0026823bd`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Repository maintainers

**Typed input and preconditions:** Pinned scheduled stale/close job and independent advisory title validation..

**Required result:** Label advisory outcome and preserve reviewed exclusions; maintenance actions do not infer policy or issue release approval.

**Failure/no-effect boundary:** Advisory success does not approve PR merge or release.

**Acceptance cases (NotRun):**

- B108-20-A: Invalid title reports advisory result only.
- B108-20-B: Work under protected active status remains excluded under proposed policy.


---

## Candidate 105: canonical companion reconciliation

# Ownership

This file owns the named automation workflow’s triggers, inputs, outputs and evidence gates in [`.github/workflows/repo-management.yml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/repo-management.yml). Start at the pinned review anchor **name**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own product semantics or approve releases merely because a job succeeds.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/.github/workflows/repo-management.yml#L24): PR validation is a review observation, not authorization to merge; preserve the exact reviewed head and separate owner decision.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

# Integration

```text
provider input or owner evidence
   ↓
.github/workflows/repo-management.yml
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

Preserve versioned workflow input/output names and artifact digests; never export credentials or secret logs.

# Testing

File-specific proposed acceptance (NotRun): Synthetic check passes on head H1 but displayed candidate H2 differs; show stale review and no merge result.

Validate job dependencies and required-check coverage; verify conditional or skipped jobs do not qualify deployment. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned canonical companion retained verbatim above.]


---

# F0013 · .github/workflows/repo-management.yml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/repo-management.yml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/docs/trust-ci/workflows/repo-management.yml.md)

Source Git blob: efc72632ff679b39e05ff62efccc6ff0026823bd. Companion SHA-256: fc7076d3e8c6762d65a34d017df899f2504253a55342b4b018016fcf5df9f61a.

Review type: workflow. Static source verified; runtime NotRun.

### Review anchors

- [name, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/repo-management.yml#L1)
- [on, L3](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/repo-management.yml#L3)
- [jobs, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/repo-management.yml#L9)

### Implementation boundary

**Preserve:** Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Compare triggers, permission scope and required check identity in the evaluated base/candidate configuration. Record executed job and exact event and artifact. A YAML declaration and a skipped step are not coverage.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
