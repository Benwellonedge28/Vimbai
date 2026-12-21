# Tax reporting facade

Pinned source: [rust/crates/calculations/tax_reporting/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/lib.rs). Git blob `6acdb6d3a75ab9407000fffee7f6e7fc5f100df1`.

**Observed at the pin.** Exports seven pure calculator modules for credit, group, VAT, provision, risk, grants and XBRL; dates caller-provided.

**Implementation and preservation contract.** Keep paths and wire conventions; no submission, run-time mounted API or posting inferred.

**Acceptance and floor.** Compile current imports and compare same supplied input/date result without I/O.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/tax_reporting/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/lib.rs). Start at the pinned review anchor **mod credit**, line 19; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 6acdb6d3a75ab9407000fffee7f6e7fc5f100df1): Independent VAT, credit, provision and XBRL modules exist.

Proposed qualified behavior: Every result retains evidence kind/coverage and no approving, submitting or settlement state changes inside calculations.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax_reporting/src/lib.rs:25` (`pub mod xbrl;`): Library provides XBRL, VAT, provision and grant computations as separate stateless modules.

Reconciliation rule: Keep exported result schemas separate; generated reporting artifacts cannot be coerced into return, provision or payment evidence solely by shared attributes.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax_reporting/src/lib.rs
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

File-specific proposed acceptance (NotRun): Given a generated artifact with entity and year equal to a draft return, preserve the two result types and reject cross-type evidence substitution.

Proposed acceptance IDs TFX04, TFX08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0830 · rust/crates/calculations/tax_reporting/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/lib.rs.md)

Source Git blob: 6acdb6d3a75ab9407000fffee7f6e7fc5f100df1. Companion SHA-256: f300420486544edfb7c002758b8d9c39126ac7abdbc1d8238db0c4b5ad68f64e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/Cargo.toml): vimbai_tax_reporting. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod credit, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/lib.rs#L19)
- [mod grants, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/lib.rs#L20)
- [mod group, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/lib.rs#L21)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
