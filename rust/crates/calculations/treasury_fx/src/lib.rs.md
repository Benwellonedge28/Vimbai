# Treasury numerical facade

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The parts of this crate and the small helpers they share. Every part works in exact decimals. Amounts are answered as text with two decimals and
ratios as text with four, unless a page says otherwise. A figure that cannot be worked out is null, and one that cannot be read is refused.

Names are used through their own file, such as `treasury_fx::cash`. The crate no longer repeats them at the top. Every calculator has an address under
`/calc/`; its name is in the page of its file.

Pinned source: [rust/crates/calculations/treasury_fx/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/lib.rs). Git blob `2fb690a8709349a85b7c183dec631719e8a5a68e`.

**Observed at the pin.** Exports analytics, cash, FX, liquidity and derivative model modules under stable public paths.

**Implementation and preservation contract.** Preserve facade and Common ownership; no settlement or currently mounted API inferred.

**Acceptance and floor.** Verify existing imports and dispatch parity on direct fixture; no external calls.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/treasury_fx/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/lib.rs). Start at the pinned review anchor **mod analytics**, line 6; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 56 source observation at 2187ba166dcc (blob 2fb690a8709349a85b7c183dec631719e8a5a68e): Crate exposes analytics, cash, forecast and derivative modules separately.

Proposed qualified behavior: Pure calculations carry version and input assumptions and must not call stores or settlement providers.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/treasury_fx/src/lib.rs:15` (`pub mod fx_translation;`): Library exposes translation, rate, valuation and analytic modules separately.

Reconciliation rule: The facade does not collapse translation snapshots and valuation records into a single result identity when displayed numbers coincide.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/treasury_fx/src/lib.rs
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

File-specific proposed acceptance (NotRun): Create two synthetic outputs of the same amount, one translation and one valuation; readers preserve their distinct result classes and input references.

Proposed acceptance IDs LQX09, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0848 · rust/crates/calculations/treasury_fx/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/lib.rs.md)

Source Git blob: 2fb690a8709349a85b7c183dec631719e8a5a68e. Companion SHA-256: 78096cbe17f14cc4f64bbc096c5b048bb1c696fcd04dff2e13a7c5aae02cfe91.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/Cargo.toml): vimbai_treasury_fx. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod analytics, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/lib.rs#L6)
- [mod cash, L7](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/lib.rs#L7)
- [mod cash_forecast, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/lib.rs#L8)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
