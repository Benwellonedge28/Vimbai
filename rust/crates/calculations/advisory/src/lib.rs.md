# Advisory facade and compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The parts of this crate. Every part works in exact decimals; amounts are answered as text with two places and ratios with four. Names are used through
their own file, such as `advisory::studies`. The small helpers they share are in [figures.rs](../../../common/src/figures.rs.md). Every calculator has an
address under `/calc/`, named in the page of its file.

Pinned source: [rust/crates/calculations/advisory/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/advisory/src/lib.rs). Git blob `6192ece76391ebc782a0b61367f5e98a0a8517bd`.

**Observed at the pin.** Exports six modules and analyzers, Common helpers and JSON adapter functions including num, money_of, rows, flag_on, r2 and div.

**Implementation and preservation contract.** Keep root exports, Common ownership and float/decimal distinctions. No record persistence or accounting receipt.

**Acceptance and floor.** Check analyzer imports and parity for pooling, covenant, construction and material weakness fixtures.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/advisory/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/lib.rs). Start at the pinned review anchor **mod audit**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/advisory/src/lib.rs:12` (`pub mod substantive_testing;`): The advisory facade declares substantive testing as a separate module alongside other calculations.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Retain module identity and exact evaluation request schema in result provenance; the facade exports do not confer authority over audit review decisions.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/advisory/src/lib.rs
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

File-specific proposed acceptance (NotRun): Invoke two mock module identifiers with distinct request editions and one unavailable result; facade preserves two result types and no reviewed audit state.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0668 · rust/crates/calculations/advisory/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/lib.rs.md)

Source Git blob: 6192ece76391ebc782a0b61367f5e98a0a8517bd. Companion SHA-256: 5fb4ca6c96e75856747427bd40bc632038e9a3920b3c708f2f1df97c2e8c6b94.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/Cargo.toml): vimbai_advisory. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod audit, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/lib.rs#L8)
- [mod contracts, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/lib.rs#L9)
- [mod portfolios, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/advisory/src/lib.rs#L10)

Local test declarations located: 9; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
