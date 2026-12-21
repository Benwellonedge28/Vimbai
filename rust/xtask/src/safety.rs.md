# Repository Safe Rust static gate

Source: [rust/xtask/src/safety.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/safety.rs). Pinned Git blob `09d8f8293528aaac7b7a91696702ec638a007340`.

**Observed source behavior:** crate_roots identifies roots; roots_without_the_attribute checks forbid(unsafe_code); unsafe_that_does_something scans source; python_files checks tracked Python.

**Continuation and compatibility contract:** Retain all current checks. Require an exhaustive explicit build-target and supported-feature matrix for qualification, including test/build/example roots; classify externally generated/dependency code separately. No writes.

**Acceptance and proof limit:** A new first-party example without the rule or compiled unsafe effect blocks. A static attribute check on default roots is not runtime or dependency safety proof.

Design-only; runtime evidence NotRun.


## Reconciled owner-bound implementation handoff (NotRun)

Pinned source-backed: [safety.rs](safety.rs) line 43. The static source scan has an explicit empty-root branch, so absence of scanned Rust roots is distinguished from a successful review with no missing attributes.

Required invariant: A review report must retain the evaluated source manifest identity and distinguish no eligible Rust roots from a complete review with no findings; it is not runtime certification.

Proposed acceptance (NotRun): Use synthetic catalogue records for an empty manifest and a nonempty manifest with every attribute marker present; require separate coverage outcomes and do not claim actual code execution.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/safety.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/safety.rs). Start at the pinned review anchor **const ATTRIBUTE**, line 11; an anchor is not a verified runtime effect.

#### Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

#### Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/safety.rs
   ↓
declared downstream component or operator
```

#### Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

#### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

#### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

#### Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

#### Serialization

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

#### Testing

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---



---

#### F1736 · rust/xtask/src/safety.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/safety.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/safety.rs.md)

Source Git blob: 09d8f8293528aaac7b7a91696702ec638a007340. Companion SHA-256: 525dd513fa88ed69590ca523e1a0ba95bdaa4e75e43b9cad6555eb9ea63e0c5b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const ATTRIBUTE, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/safety.rs#L11)
- [fn crate_roots, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/safety.rs#L15)
- [fn is_a_crate_root, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/safety.rs#L22)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
