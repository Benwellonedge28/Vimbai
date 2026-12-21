# xtask command dispatch

Pinned source: [rust/xtask/src/main.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/main.rs). Git blob `088a1f1cb0dda586856de54e8be842cb56e71e24`.

**Observed at the pin.** The match arms route catalog, owners, OpenAPI check/generation, domains, Flutter, manifests, roadmap and other commands with distinct problem/result handling.

**Implementation and preservation contract.** Preserve existing command names, output intent and write/check distinction; new commands need explicit dispatch plus help and test entries.

**Acceptance and floor.** Unsupported command does not act as successful verification; known check mode does not overwrite generated artifacts.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/xtask/src/main.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/main.rs). Start at the pinned review anchor **const USAGE**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/main.rs:57` (`fn main() -> ExitCode {`): The tooling entry point returns an exit code representing an invocation outcome.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Retain command identity and exact observed exit status in check evidence rather than transferring a successful status across commands.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/main.rs
   ↓
declared downstream component or operator
```

# Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

# Serialization

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Supply mock invocation A with exit zero and B not invoked; report A exit observed, B NotRun, without executing or changing any command.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1724 · rust/xtask/src/main.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/main.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/main.rs.md)

Source Git blob: 088a1f1cb0dda586856de54e8be842cb56e71e24. Companion SHA-256: fa6f048187c3db02be7f657c356a4f51bc22187f8a53669247a29a459dbb6dc5.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [const USAGE, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/main.rs#L17)
- [fn main, L57](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/main.rs#L57)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
