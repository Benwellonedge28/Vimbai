# File companion: preflight.sh

**Exact source:** [scripts/preflight.sh](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/scripts/preflight.sh)

**Git blob:** `af0cd737aef37db6bdd5a8c52ba38a5a16e74266` · 5807 bytes · mode `100755`

**Profile and scope:** Operator script. Scope applies to this pinned file only. [Implementation profiles](../review/BATCH-106-PATH-READINESS-PROFILES.md).

The file identity and existing path are verified from the pinned Git tree; the assigned profile is a proposed boundary inferred from the path, not a source-level audit.

**Acceptance (NotRun):** Select the qualified and failed/unavailable case in the assigned profile. Before marking this file ready, record the precise callable/command, required input, unchanged legacy output, and independently observed effect or no-effect.

Preserve legacy behavior and existing public interfaces until explicitly replaced under a versioned compatibility plan. Report source drift, missing ownership or unclear file semantics as blocked readiness, not as an assumed success.


## Batch 108 readiness rider: Represent skips and tools explicitly

[Review scope](../review/BATCH-108-BUILD-DEPLOYMENT-PACKET.md). Existing design and scoped repository observations reconciled in this build and deployment packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `af0cd737aef37db6bdd5a8c52ba38a5a16e74266`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** CI and developer preflight owners

**Typed input and preconditions:** Pinned script builds local and sync binaries, may start local Postgres and can skip optional missing tools..

**Required result:** Record per-lane input digest, desired/native lane, execution signal, skip reason and outcome. Dev overall result remains compatible with informative skip.

**Failure/no-effect boundary:** A binary build, missing Go/Flutter tool or skipped Postgres suite cannot count as pass for its lane.

**Acceptance cases (NotRun):**

- B108-10-A: No Postgres runner yields NotRun for deployment-store tests.
- B108-10-B: Matching candidate and database with executed cases permit that lane only, not mobile or gateway qualification.


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`scripts/preflight.sh`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/preflight.sh). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Observed pinned source `scripts/preflight.sh:2` (`# Everything CI will check, run before you push.`): The script explicitly documents a local verification role before external publishing.

Revision 50 source observation at 2187ba166dcc (blob af0cd737aef37db6bdd5a8c52ba38a5a16e74266): Preflight is paired with pipeline equivalence via xtask.

Proposed readiness behavior: Mark every skipped tool/backend/environment NotRun or Blocked; identify artifact it did not qualify.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Record each requested check name, observed local execution result and source revision independently from workflow check declarations; unavailable execution cannot be counted as passed.

# Integration

```text
qualified upstream component input
   ↓
scripts/preflight.sh
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers.

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Mock documented checks A and B with observed result A only; retain A result and B NotRun, no active script execution or changes.

Proposed acceptance IDs DR03, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1766 · scripts/preflight.sh

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/preflight.sh) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/preflight.sh.md)

Source Git blob: af0cd737aef37db6bdd5a8c52ba38a5a16e74266. Companion SHA-256: a9cf834dfeb7d93e6bbc1ff053eab287e3b216b4662d0f8d4ffc8893348ceb97.

Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/preflight.sh#L1)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
