# Tax module and JSON compatibility

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The addresses of the tax calculators. An amount that cannot be read is refused by name; until 2026-12-26 it counted as 0. The calculators themselves are described on their own pages.

Pinned source: [rust/crates/calculations/tax/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/lib.rs). Git blob `bddcbaf4f2b5979908e85d0b45f60d4783019b32`.

**Observed at the pin.** Exports modules and wrappers for filings, returns, calculation, provision, transfer pricing and compliance.

**Implementation and preservation contract.** Preserve dispatch and error shape; code export does not prove HTTP mounting, filing, posting or funds movement.

**Acceptance and floor.** Compare each wrapper to direct valid and malformed input cases.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/tax/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/lib.rs). Start at the pinned review anchor **mod capital_gains**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob bddcbaf4f2b5979908e85d0b45f60d4783019b32): Separate JSON paths for filing assessment, returns and provision calculation exist.

Proposed qualified behavior: Emit typed compatibility/proposed status and owner qualification separately; no gateway action from a computation.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/lib.rs:15` (`pub mod filings;`): Library exposes filing assessment separately from return preparation and other pure calculations.

Reconciliation rule: Keep obligation assessment and return calculation type identities separate even if both JSON envelopes share company and year.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/lib.rs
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

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Use a synthetic filing status payload at the preparation boundary; proposed typed adapter rejects the wrong result kind rather than recording a prepared return.

Proposed acceptance IDs TFX02, TFX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0819 · rust/crates/calculations/tax/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/lib.rs.md)

Source Git blob: bddcbaf4f2b5979908e85d0b45f60d4783019b32. Companion SHA-256: 2a62e5f7f4611bcc73e2fc2157ffd29e5e04a9912f06922d89e22afec6be8613.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod capital_gains, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/lib.rs#L13)
- [mod corporate, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/lib.rs#L14)
- [mod filings, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/lib.rs#L15)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
