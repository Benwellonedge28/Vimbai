# Group accounting exports

Pinned source: [rust/crates/calculations/group_accounting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/lib.rs). Git blob `a191d4d5b67af3422eff550358d8f05eac8ceb0c`.

**Observed at the pin.** Exports typed consolidation, acquisition, partnership and pension plus JSON wrappers; common helpers reused.

**Implementation and preservation contract.** Keep pure and facade compatibility; no route proof, ownership effect or authorization from export.

**Acceptance and floor.** Compile existing helper imports, compare wrapper output on pinned fixture.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/group_accounting/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/lib.rs). Start at the pinned review anchor **mod business_combination**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/group_accounting/src/lib.rs:16` (`pub mod consolidation_views;`): The group accounting facade exposes calculation views separately from primary consolidation modules.

Revision 53 source observation at 2187ba166dcc (blob a191d4d5b67af3422eff550358d8f05eac8ceb0c): Group accounting has no clock or database.

Proposed protected behavior: Caller provides pinned provenance and as-of time; calculated snapshot never proves workflow state.

Revision 25 source observation at 2187ba166dcc (blob a191d4d5b67af3422eff550358d8f05eac8ceb0c): The pinned crate exports separate consolidation, acquisition, disposal and related functions.

Proposed protected behavior: Keep compatibility exports and instrument their qualification status. Only typed complete exact inputs enter protected arithmetic; accounting policy stays with Accounting, delivery with Reporting and posting evidence with the ledger owners.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve view schema identity and original calculation reference independently; one rendered view cannot replace another result edition.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/group_accounting/src/lib.rs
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

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Protected representation: Report calculation provenance and version without including protected Book disclosure details.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Compute mocked consolidated result R1 and two views V1/V2 derived from R1; retain shared source result with distinct view identities and no revised calculation inferred.

Proposed acceptance IDs GCX05, GCX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs GC05, GC12, GC14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0753 · rust/crates/calculations/group_accounting/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/lib.rs.md)

Source Git blob: a191d4d5b67af3422eff550358d8f05eac8ceb0c. Companion SHA-256: 193070f438379e8507725480063f6d6672ab451845b446e928ff49764fd1d8db.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/Cargo.toml): vimbai_group_accounting. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod business_combination, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/lib.rs#L12)
- [mod buyout, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/lib.rs#L13)
- [mod combination, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/group_accounting/src/lib.rs#L14)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
