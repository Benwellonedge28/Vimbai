# Assurance JSON entrypoints

Pinned source: [rust/crates/calculations/assurance/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/lib.rs). Git blob `dfb9403d6ae4a438dc6d78e22162719081d26dae`.

**Observed at the pin.** Four from_json wrappers dispatch to due diligence, evidence, going concern and governance module functions.

**Implementation and preservation contract.** Preserve result/error passthrough and no authorization, posting or independent assurance effect.

**Acceptance and floor.** Compare each wrapper to direct result and negative fixture under same input; no date or metadata rewrite.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/assurance/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/lib.rs). Start at the pinned review anchor **mod due_diligence**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/assurance/src/lib.rs:9` (`pub mod evidence;`): The assurance facade exports evidence separately from due diligence, going concern and governance modules.

Revision 54 source observation at 2187ba166dcc (blob dfb9403d6ae4a438dc6d78e22162719081d26dae): Separate JSON functions dispatch evidence, going concern, governance and due diligence calculations.

Proposed protected behavior: Return advisory typed outputs per method with explicit qualification, never an audit opinion, published report or authorization.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep each result kind distinct across facade exports; a returned evidence calculation cannot be relabelled as reviewed due diligence.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/assurance/src/lib.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Pin provider/config selection and registration ordering; reject ambiguity before exposing the composition.

# Resource safety

Bound dependency setup and startup cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock evidence calculation result and absent due diligence result; facade retains available evidence calculation and due diligence NotRun.

Proposed acceptance IDs ASX04, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0678 · rust/crates/calculations/assurance/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/lib.rs.md)

Source Git blob: dfb9403d6ae4a438dc6d78e22162719081d26dae. Companion SHA-256: bea349a9e241c5f1faa21483c22390e930c0a4e61f52dfc610c9d275c3c35c21.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/Cargo.toml): vimbai_assurance. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod due_diligence, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/lib.rs#L8)
- [mod evidence, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/lib.rs#L9)
- [mod going_concern, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/lib.rs#L10)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
