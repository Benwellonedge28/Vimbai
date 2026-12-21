# Variance exports and compatibility scope

Pinned source: [rust/crates/calculations/variance/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/variance/src/lib.rs). Git blob `0ac38cf225ff6aa1295798062daeaeaf28957a55`.

**Observed at the pin.** Current module declares generic, labour and sales; comments reference material history but do not make material an exported module here.

**Implementation and preservation contract.** Retain actual public reexports; do not invent absent material API from narrative. Numerical estimates do not own payroll, budget approval or journal effects.

**Acceptance and floor.** Verify legacy function imports and precise endpoint authority through caller mapping; no claim of material support based on comments.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/variance/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/variance/src/lib.rs). Start at the pinned review anchor **mod generic**, line 16; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/variance/src/lib.rs:17` (`pub mod labour;`): The variance facade declares labour calculations separately from generic and sales variance modules.

Revision 55 source observation at 2187ba166dcc (blob 0ac38cf225ff6aa1295798062daeaeaf28957a55): Exports generic, sales and labour modules.

Proposed qualified behavior: Each adapter carries method sign convention, stable IDs and original result precision; no ledger correction endpoint belongs here.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep variance result dimensions and input types distinct across facade modules, with source type explicit even where field names coincide.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/variance/src/lib.rs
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

File-specific proposed acceptance (NotRun): Mock labour and sales variance outputs with same numeric result; preserve distinct result types and unavailable combined total without common basis.

Proposed acceptance IDs BPX07, BPX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0858 · rust/crates/calculations/variance/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/variance/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/variance/src/lib.rs.md)

Source Git blob: 0ac38cf225ff6aa1295798062daeaeaf28957a55. Companion SHA-256: ba9f123bf6cce1b4922730b43ed478c8417fc3f0e25c3fb847475811bcc627b8.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/variance/Cargo.toml): vimbai_variance. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod generic, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/variance/src/lib.rs#L16)
- [mod labour, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/variance/src/lib.rs#L17)
- [mod sales, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/variance/src/lib.rs#L18)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
