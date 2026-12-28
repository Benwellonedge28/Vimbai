# IFRS named pure facade

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One file for each standard. Every part works in exact decimals; amounts are answered as text. Names are used through their own file, such as
`ifrs::revenue`. The report on segments and the interim figures came here from `ratios_statements` on 2026-12-26, so each has one place.

Pinned source: [rust/crates/calculations/ifrs/src/lib.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/lib.rs). Git blob `94617c9b8b772ae61e4735b145576c2aa7a3ace2`.

**Observed at the pin.** Exports eight modules and helpers; JSON lease wrappers use lease management compatibility module; provisions wrapper delegates to provisions.

**Implementation and preservation contract.** Preserve exported symbols and error/result passthrough; no mounted route or standards qualification inferred.

**Acceptance and floor.** Compare each wrapper against direct module with valid/malformed inputs; do not redirect older wrapper silently to measure_lease_liability.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns declared module wiring and exports in [`rust/crates/calculations/ifrs/src/lib.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lib.rs). Start at the pinned review anchor **mod instruments**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own the business, storage, policy, or arithmetic guarantees delegated to its children. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/ifrs/src/lib.rs:11` (`pub mod interim;`): The standards-oriented calculation facade declares interim calculations separately from leases, provisions and instrument modules.

Revision 58 source observation at 2187ba166dcc (blob 94617c9b8b772ae61e4735b145576c2aa7a3ace2): Lease management and lease accounting have different modules.

Proposed qualified behavior: Use named versions and well-typed result disposition, independent of release, payment or accounting authority.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Maintain independent calculation request and result schema identifiers at module boundary; do not infer standards applicability from a module name.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/ifrs/src/lib.rs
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

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Expose delegated versioned types; do not create a second serialization authority.

# Testing

File-specific proposed acceptance (NotRun): Mock result under interim module and missing lease calculation result; preserve independent availability and applicability unknown absent owner qualification.

Proposed acceptance IDs ASR05, ASR07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Check module exposure, missing/ambiguous dependency refusal, and supported provider composition. Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0762 · rust/crates/calculations/ifrs/src/lib.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lib.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lib.rs.md)

Source Git blob: 94617c9b8b772ae61e4735b145576c2aa7a3ace2. Companion SHA-256: 1f54dc12413a75e3222fca736e1a2abf81f9bc1189447c0fcc34f2e164d5edb4.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/Cargo.toml): vimbai_ifrs. Review type: module or composition root. Static source verified; runtime NotRun.

### Review anchors

- [mod instruments, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lib.rs#L10)
- [mod interim, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lib.rs#L11)
- [mod lease_accounting, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/lib.rs#L12)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
