# Cost Accounting export seam

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What things cost to make, what they should have cost, and what to make with what there is. Rules for every file:

- Amounts are exact decimals, and leave as text.
- A figure that is needed and was not sent is refused by name. One that cannot be worked out is null.
- Nothing is divided by zero.
- These are sums. Nothing is recorded, posted or approved.

Each file answers its own addresses, so there is no `wire.rs` any more. The part a job keeps is saved by `vimbai_service_costing`.

Pinned source: [rust/crates/calculations/cost_accounting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/cost_accounting/src/lib.rs). Git blob `4350b406470b84ff669dd1e9b13a8e3b1ee76781`.

**Observed at the pin.** Exports catalog of costing formulas and compatibility wire module.

**Implementation and preservation contract.** Keep exact exports; historic migration comments are not proof of mounted paths or ledger effects.

**Acceptance and floor.** Compile owner-approved import fixtures; contrast exact and legacy wrappers.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/cost_accounting/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/cost_accounting/src/lib.rs). Start at the pinned review anchor **mod absorption**, line 14; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/cost_accounting/src/lib.rs:14` (`pub mod absorption;`): The cost-accounting facade declares absorption separately from activity-based and actual-cost functions.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep cost method identifier and input edition explicit during facade mapping, preventing equal amounts from replacing distinct allocation methods.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/cost_accounting/src/lib.rs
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

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Return two mock cost values equal but with absorption and activity-based method IDs; preserve distinct method metadata with no authority claim.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0716 · rust/crates/calculations/cost_accounting/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/cost_accounting/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/cost_accounting/src/lib.rs.md)

Source Git blob: 4350b406470b84ff669dd1e9b13a8e3b1ee76781. Companion SHA-256: 81333cc8f9af6708ea3a4dbbd6d70ded2d54609ea2ac8acca268affff479e53c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/cost_accounting/Cargo.toml): vimbai_cost_accounting. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod absorption, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/cost_accounting/src/lib.rs#L14)
- [mod activity_based, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/cost_accounting/src/lib.rs#L15)
- [mod actual_cost, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/cost_accounting/src/lib.rs#L16)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Check item/unit and authorized layer/currency provenance against exact owner snapshots. Verify whether effect is computation only or qualified movement; no inferred financial posting.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
