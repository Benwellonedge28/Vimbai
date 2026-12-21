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


---

## Candidate 108: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`scripts/make_offline_bundle.sh`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/make_offline_bundle.sh). Start at the pinned review anchor **first non-blank line; semantic anchor review needed**, line 1; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority.

# Invariants

Observed pinned source `scripts/make_offline_bundle.sh:2` (`# Put everything a machine needs for offline Vimbai into one directory.`): The bundle script describes output preparation for offline use as a separate activity from running the application.

Revision 50 source observation at 2187ba166dcc (blob 53c6c1ecf60c98d5848aba84fee94b8c77008395): Script builds/copies one local Rust binary and writes usage note.

Proposed readiness behavior: Bind target ABI and digest, verify clean air-gapped boot and independent Book restore. Packaging alone does not qualify offline operation.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Bundle inventory records included artifacts and independently observed file-byte verification, separate from application installation or successful operation.

# Integration

```text
qualified upstream component input
   ↓
scripts/make_offline_bundle.sh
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

File-specific proposed acceptance (NotRun): Given mock package inventory naming binary and note but no artifact bytes, report declared entries and artifact verification NotRun, no install or run.

Proposed acceptance IDs DR07, DR10, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1765 · scripts/make_offline_bundle.sh

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/make_offline_bundle.sh) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/make_offline_bundle.sh.md)

Source Git blob: 53c6c1ecf60c98d5848aba84fee94b8c77008395. Companion SHA-256: bcb765b343a0f3a0b7f24ef4c4ebff4c5e7db278d7ecfb1eca3664dd483a32f0.

Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [first non-blank line; semantic anchor review needed, L1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/scripts/make_offline_bundle.sh#L1)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../rust/crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
