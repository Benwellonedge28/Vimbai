# Market risk facade

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Everything in this crate is an exact decimal. Amounts are answered as text with two places, and ratios with four. A figure that cannot be read is refused.

| Rule | Where it is tested |
| --- | --- |
| An unreadable figure is refused | `a_figure_that_cannot_be_read_is_refused` |

Pinned source: [rust/crates/calculations/market_risk/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/lib.rs). Git blob `e851005b5db0751cb4d79b7a766bcc95b845489f`.

**Observed at the pin.** Exports options, VaR, credit, fraud, distress, regulatory and operational logic including operational JSON adapter.

**Implementation and preservation contract.** Keep pure exports and propagate parse errors; no trading, credit or mounted route authority.

**Acceptance and floor.** Compare direct and wrapper results with valid/invalid synthetic payloads.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/market_risk/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/lib.rs). Start at the pinned review anchor **mod credit**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/market_risk/src/lib.rs:11` (`pub mod credit;`): The calculation facade declares credit as a separate module from other risk-related calculations.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve requested calculation kind and source dataset edition independently from returned score or numeric result; no score is an underwriting or market-action decision.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/market_risk/src/lib.rs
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

File-specific proposed acceptance (NotRun): Given two mock calculation result types credit and operational with equal numbers, retain distinct calculation identifiers and no external action or decision status.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0771 · rust/crates/calculations/market_risk/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/lib.rs.md)

Source Git blob: e851005b5db0751cb4d79b7a766bcc95b845489f. Companion SHA-256: b9c2ee6bb4179d9b10181bb658ed43aa47b542f2801824405fd473f5ee952d7c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/Cargo.toml): vimbai_market_risk. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod credit, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/lib.rs#L11)
- [mod distress, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/lib.rs#L12)
- [mod fraud, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/lib.rs#L13)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
