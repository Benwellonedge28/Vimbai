# Budgeting package export seam

Pinned source: [rust/crates/calculations/budgeting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/budgeting/src/lib.rs). Git blob `2720f80167ccbab099d0331cd4dde46c64f73dae`.

**Observed at the pin.** Exports budget, capex, cash, flexible, forecasting, master, zero_based and selected root interfaces.

**Implementation and preservation contract.** Preserve module paths and root exports; remain pure, not a second owner of appropriations or Book balance.

**Acceptance and floor.** Compile consumer import of prepare_master_budget with existing request/result and independent metric forecast path.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/budgeting/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/budgeting/src/lib.rs). Start at the pinned review anchor **mod budget**, line 14; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 55 source observation at 2187ba166dcc (blob 2720f80167ccbab099d0331cd4dde46c64f73dae): Exposes budgeting, capex, cash, flexible, forecasting, master and zero-based modules.

Proposed qualified behavior: Document method-specific schema and qualification; none of these exports can move money, reserve a line or bless reported actuals.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source (line 18, `pub mod forecasting;`): The library exposes budgeting and metric forecasting modules separately and aliases the latter request and result in its public surface.

Reconciliation rule: The two forecast request families retain explicit distinct type paths and output provenance even when caller labels are identical; no implicit conversion or persistence is added at the re-export seam.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/budgeting/src/lib.rs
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

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Compile proposed isolated API acceptance fixtures importing both ForecastRequest and MetricForecastRequest under distinct names, verify that signatures remain unambiguous, and ensure no Book-write call exists in the fixture.

Proposed acceptance IDs BPX01, BPX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0685 · rust/crates/calculations/budgeting/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/budgeting/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/budgeting/src/lib.rs.md)

Source Git blob: 2720f80167ccbab099d0331cd4dde46c64f73dae. Companion SHA-256: 9a67934ee678f68bf5f200aa9f42de2e417dd51d2cbc1c7c2f2a222ad2742262.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/budgeting/Cargo.toml): vimbai_budgeting. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod budget, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/budgeting/src/lib.rs#L14)
- [mod capex, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/budgeting/src/lib.rs#L15)
- [mod cash, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/budgeting/src/lib.rs#L16)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
