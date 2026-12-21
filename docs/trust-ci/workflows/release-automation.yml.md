# File companion: release-automation.yml

**Exact source:** [.github/workflows/release-automation.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/release-automation.yml)

**Git blob:** `301ea02579807803a4e8bc0109c621d9a6370e98` · 684 bytes · mode `100644`

**Profile and scope:** CI/workflow. Scope applies to this pinned file only. [Implementation profiles](../../../review/BATCH-106-PATH-READINESS-PROFILES.md).

**Pinned source observation:** Matches version tags and generates release notes, while the changelog step is not mandatory.

**Per-file requirement:** Separate generated notes from approved tested artifact; verify exact tag and artifact digest against required executed evidence before calling the release qualified.

**Acceptance (NotRun):** Tag points at candidate B but test receipts cover candidate A: no qualified release status regardless of notes.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.

[Adjacent design](WORKFLOWS-DESIGN.md).


---

## Candidate 105: canonical companion reconciliation

# Ownership

This file owns the named automation workflow’s triggers, inputs, outputs and evidence gates in [`.github/workflows/release-automation.yml`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/release-automation.yml). Start at the pinned review anchor **name**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own product semantics or approve releases merely because a job succeeds.

# Invariants

Exact source observation at [pinned file](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/.github/workflows/release-automation.yml#L12): Release job declaration is not a published release; artifact source revision, recorded release identifier and evidence status remain separate.

Revision 50 source observation at 2187ba166dcc (blob 301ea02579807803a4e8bc0109c621d9a6370e98): Creates GitHub release from changelog workflow.

Proposed readiness behavior: Bind selected artifacts and qualification evidence; release entry is neither deployment nor recovered state.

Revision 44 source observation at 2187ba166dcc (blob 301ea02579807803a4e8bc0109c621d9a6370e98): Workflow generates changelog and creates GitHub release.

Proposed protected behavior: Release existence is not deployment evidence; bind actual artifact digest and independent backend qualification.

Separate accepted input, owner result and projected status; keep existing reader/adapter compatibility. File-specific preservation: Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

# Integration

```text
provider input or owner evidence
   ↓
.github/workflows/release-automation.yml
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

File-specific proposed acceptance (NotRun): Fake candidate V with completed build but no release ID, return prepared candidate and publication NotRun.

Proposed acceptance IDs DR02, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs SR03, SR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Validate job dependencies and required-check coverage; verify conditional or skipped jobs do not qualify deployment. Compare unchanged legacy output with an unavailable provider or incomplete cut; verify no false success. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned canonical companion retained verbatim above.]


---

# F0012 · .github/workflows/release-automation.yml

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/release-automation.yml) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/docs/trust-ci/workflows/release-automation.yml.md)

Source Git blob: 301ea02579807803a4e8bc0109c621d9a6370e98. Companion SHA-256: 57c4e87bf9493478c48ee63fdb26c77d2014b4a1bbc1f08b0dc6ea7a1591758b.

Review type: workflow. Static source verified; runtime NotRun.

### Review anchors

- [name, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/release-automation.yml#L1)
- [on, L3](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/release-automation.yml#L3)
- [permissions, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/.github/workflows/release-automation.yml#L8)

### Implementation boundary

**Preserve:** Bind build digest, job and exact deployment profile. Do not infer release from a passed job on different inputs.

**View and provider compatibility:** Treat the descriptor/alias as a view or routing hint, not authority. Exercise unchanged legacy route, hidden unsupported action, current authorized scope and wrong-profile denial.

**Evidence required:** Compare triggers, permission scope and required check identity in the evaluated base/candidate configuration. Record executed job and exact event and artifact. A YAML declaration and a skipped step are not coverage.

[Shared Books contract](../../../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
