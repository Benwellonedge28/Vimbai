# Local preflight versus CI command list

Pinned source: [rust/xtask/src/preflight.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/preflight.rs). Git blob `366e624a99aa46547b31c1840f55faabb59d6cac`.

**Observed at the pin.** checks_in_workflows and checks_in_preflight identify supported cargo, go, dart and flutter verdict commands; checks_missing_from_preflight compares coverage.

**Implementation and preservation contract.** Keep textual checks and required non-empty evidence. Separate command presence from a run receipt, exact parameters and candidate outcomes.

**Acceptance and floor.** CI-only flutter analyze or format is reported; matching command names never count as actual execution.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/preflight.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/preflight.rs). Start at the pinned review anchor **const VERDICTS**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/preflight.rs:53` (`pub fn checks_missing_from_preflight(root: &Path) -> Vec<String> {`): The preflight checker enumerates checks required by workflows but absent in the local script.

Revision 50 source observation at 2187ba166dcc (blob 366e624a99aa46547b31c1840f55faabb59d6cac): Module detects divergence between scripts and CI checks.

Proposed readiness behavior: Static parity certifies invocation structure only; capture actual tool execution and scope independently.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Treat each missing check identity as explicit static coverage gap; a local pass cannot substitute for missing hosted execution evidence.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/preflight.rs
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

File-specific proposed acceptance (NotRun): Given mock workflow checks A and B and local list A only, report missing B; no claim of hosted execution for either.

Proposed acceptance IDs DR03, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1730 · rust/xtask/src/preflight.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/preflight.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/preflight.rs.md)

Source Git blob: 366e624a99aa46547b31c1840f55faabb59d6cac. Companion SHA-256: fe0a7299d538145d771c18618b416174b40ab97d2f006bfb2f965fe1bbdcb62c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const VERDICTS, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/preflight.rs#L13)
- [const TOOLS, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/preflight.rs#L16)
- [fn checks_in_workflows, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/preflight.rs#L19)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
