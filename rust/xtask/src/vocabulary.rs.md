# Purpose-based account identity

Pinned source: [rust/xtask/src/vocabulary.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/vocabulary.rs). Git blob `7919f7f207c3efcbd96965158a1a76ea3a5c8c62`.

**Observed at the pin.** declared_roles reads recognized role vocabulary; purposes_outside_roles and names_deciding_accounts test purpose and selected lookup sites.

**Implementation and preservation contract.** Preserve recognized lookup and NAME_SITES exceptions as scoped evidence. Exact accounting effect remains separately certified.

**Acceptance and floor.** Unknown purpose, freeform account name decision and justified exception have separate fixtures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Reconciled owner-bound implementation handoff (NotRun)

Pinned source-backed: [vocabulary.rs](vocabulary.rs) line 47. The pinned function reads a role catalogue from the chart declaration and normalizes labels for static review, independently of any financial operation.

Required invariant: Retain chart catalogue identity and distinguish absent role declaration evidence from an explicitly empty catalogue; label equivalence alone cannot establish a financial outcome.

Proposed acceptance (NotRun): Compare inert chart fixture descriptions for two revisions with different declared purpose identifiers despite an identical display label; preserve separate catalogue revisions without posting a journal.

### Prior proposed design requirements (not runtime evidence)

#### Ownership

This file owns the declarations and behavior scoped to this module in [`rust/xtask/src/vocabulary.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/vocabulary.rs). Start at the pinned review anchor **struct NameSite**, line 26; an anchor is not a verified runtime effect.

#### Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

#### Invariants

Preserve pinned shape and ownership; do not infer a product feature from the path or a name match. File-specific preservation: Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

#### Integration

```text
qualified upstream component input
   ↓
rust/xtask/src/vocabulary.rs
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

#### F1740 · rust/xtask/src/vocabulary.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/vocabulary.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/vocabulary.rs.md)

Source Git blob: 7919f7f207c3efcbd96965158a1a76ea3a5c8c62. Companion SHA-256: ee354bec96ff22bf52474cb32ee77b1de265277dc5451e3387a2a3a55965530a.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/Cargo.toml): xtask. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct NameSite, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/vocabulary.rs#L26)
- [const NAME_SITES, L33](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/vocabulary.rs#L33)
- [fn declared_roles, L47](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/xtask/src/vocabulary.rs#L47)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Keep exact public interfaces and ownership; do not add a duplicate authority or compatibility fallback.

**Component review only:** Verify an actual profile consumer before adding branch-specific behavior; otherwise preserve existing component rules. Path presence is not evidence a profile calls this file.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../crates/platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
