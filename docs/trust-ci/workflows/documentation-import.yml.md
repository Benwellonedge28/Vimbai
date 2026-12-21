# File companion: documentation-import.yml

**Exact source:** [.github/workflows/documentation-import.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/documentation-import.yml)

**Git blob:** `baa8fc3d4a9ae3aa23d4bd7eb001a94b8a9e92b5` · 2584 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Manual import accepts a JSON map of Markdown paths under docs, and branch/PR creation follows nonempty changes.

**Per-file requirement:** Preserve no-op for identical content and manual authorizations. Before publication require verified all-path scope, exact staged-diff digest and approval for that change set.

**Acceptance (NotRun):** This design authorizes no invocation; same-byte approved subset stays no-op, and out-of-scope entries cause no publication.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


## Batch 117 implementation handoff

Import or link checks establish document integration, not equivalent clauses or preservation of uncopied original requirements. Mark these evidence classes separately. [Cutover implementation handoff](../../../review/BATCH-117-IMPLEMENTATION-HANDOFF.md).


---

## Candidate 105: canonical companion reconciliation

# Ownership

This file owns the named automation workflow’s triggers, inputs, outputs and evidence gates in [`.github/workflows/documentation-import.yml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/documentation-import.yml). Start at the pinned review anchor **name**, line 2; an anchor is not a verified runtime effect.

# Does not own

This file does not own product semantics or approve releases merely because a job succeeds.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/.github/workflows/documentation-import.yml#L17): An import job declaration is not an accepted design update or an owner-approved repository change; reviewed source identities and result evidence remain separate.

Revision 50 source observation at 2187ba166dcc (blob baa8fc3d4a9ae3aa23d4bd7eb001a94b8a9e92b5): Workflow collects and commits documentation.

Proposed readiness behavior: Verify checksum and intended Markdown paths first; no companion becomes active resource or executable configuration.

Revision 44 source observation at 2187ba166dcc (blob baa8fc3d4a9ae3aa23d4bd7eb001a94b8a9e92b5): Workflow checks out, imports then commits documentation.

Proposed protected behavior: Validate intended paths and content before commit; companions must not become executable workflow sources or Android resources.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

# Integration

```text
provider input or owner evidence
   ↓
.github/workflows/documentation-import.yml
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

File-specific proposed acceptance (NotRun): Fixture import manifest lists two documents, one valid and one missing source citation; report one prepared and one held without asserting a PR was created.

Proposed acceptance IDs DR11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Validate job dependencies and required-check coverage; verify conditional or skipped jobs do not qualify deployment. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned canonical companion retained verbatim above.]


---

# F0007 · .github/workflows/documentation-import.yml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/documentation-import.yml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/docs/trust-ci/workflows/documentation-import.yml.md)

Source Git blob: baa8fc3d4a9ae3aa23d4bd7eb001a94b8a9e92b5. Companion SHA-256: c0d9f4fbdbe4e7d6f47dda8dd6e27693ff852b440fc12e35dd7fc07465d33e75.

Review type: workflow. Static source verified; runtime NotRun.

### Review anchors

- [name, L2](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/documentation-import.yml#L2)
- [on, L4](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/documentation-import.yml#L4)
- [permissions, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/documentation-import.yml#L12)

### Implementation boundary

**Preserve:** Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Compare triggers, permission scope and required check identity in the evaluated base/candidate configuration. Record executed job and exact event and artifact. A YAML declaration and a skipped step are not coverage.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
