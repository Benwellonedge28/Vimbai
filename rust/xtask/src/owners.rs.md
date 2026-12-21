# Route ownership attribution

Source: [rust/xtask/src/owners.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/owners.rs). Pinned Git blob `bee7421bbda4cf62c0305afca60aabcd22e0c3bc`.

**Observed source behavior:** Attributes routes through handler delegation, detects mixed prefix owner groups and files crates using domain pages.

**Continuation and compatibility contract:** Preserve the existing attribution and unattributed outcomes. Authorization and financial posting ownership must remain separately evidenced; route paths are not authority.

**Acceptance and proof limit:** Mixed results or no domain mapping remain explicit. Never assign a majority owner as permission for an outlier route.

Design-only; runtime evidence NotRun.


---

## Candidate 99: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/owners.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/owners.rs). Start at the pinned review anchor **struct Owner**, line 32; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/xtask/src/owners.rs:202` (`pub fn unattributed(root: &Path, addresses: &BTreeSet<String>) -> BTreeSet<String> {`): The route-owner scan explicitly exposes unattributed address results.

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

Reconciliation rule: Keep unknown attribution as a distinct static result and retain exact route shape and method rather than choosing the first similarly named domain.

# Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/owners.rs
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

Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

# Testing

File-specific proposed acceptance (NotRun): Use two mock route shapes with one unambiguously mapped owner and one without owner; report latter unattributed, no placeholder owner.

Pin the actual entry point and compare one valid and one rejected or unavailable baseline case. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1729 · rust/xtask/src/owners.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/owners.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/owners.rs.md)

Source Git blob: bee7421bbda4cf62c0305afca60aabcd22e0c3bc. Companion SHA-256: bd62520023a8389490685163427660ad6e37e58b26f2f38398d4de7305b5336b.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct Owner, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/owners.rs#L32)
- [fn new, L40](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/owners.rs#L40)
- [fn attributed, L52](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/owners.rs#L52)

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
