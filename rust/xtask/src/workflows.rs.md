# Workflow static checks and known limitations

Source: [rust/xtask/src/workflows.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/workflows.rs). Pinned Git blob `52cd938d86eac4d28ea12bf39b6435cfa476218e`.

**Observed source behavior:** Text-based workflow checks examine jobs block, service references, Dart triggers, Postgres test configuration and swallowed failures.

**Continuation and compatibility contract:** Keep text checks and legacy outcomes; separately require real YAML parsing and candidate-specific job execution evidence for release. Skip is NotRun/Blocked as policy defines.

**Acceptance and proof limit:** Malformed YAML with a jobs marker must not qualify as release-valid. A passing text check cannot assert an authorized or completed rollout.

Design-only; runtime evidence NotRun.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/workflows.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/workflows.rs). Start at the pinned review anchor **fn workflow_files**, line 21; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/workflows.rs:115` (`pub fn names(root: &Path) -> Vec<String> {`): The workflow scanner provides a repository-local inventory of named workflow entries.

Revision 50 source observation at 2187ba166dcc (blob 52cd938d86eac4d28ea12bf39b6435cfa476218e): Static workflow checker validates referenced jobs/local actions.

Proposed readiness behavior: A correct graph is not execution proof; required jobs cancelled/skipped remain unqualified.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Keep workflow name, source path and static parse result independent from hosted execution state; a name is not a passed job reference.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/workflows.rs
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

File-specific proposed acceptance (NotRun): List mock workflow files A and B with valid names and no hosted logs; static inventory returns two names with execution NotRun.

Proposed acceptance IDs DR03, DR11, DR12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1742 · rust/xtask/src/workflows.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/workflows.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/workflows.rs.md)

Source Git blob: 52cd938d86eac4d28ea12bf39b6435cfa476218e. Companion SHA-256: befe12b9cfdf077a9c8170832d8a33d7f0d53edffd4272959359d2467d8cb751.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn workflow_files, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/workflows.rs#L21)
- [fn named_services, L46](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/workflows.rs#L46)
- [fn problems, L76](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/workflows.rs#L76)

Local test declarations located: 2; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
