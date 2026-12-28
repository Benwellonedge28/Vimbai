# XBRL concept presence check

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The figures of a tax filing in the XBRL form. The values are exact decimals, written as text.

| Rule | Where it is tested |
| --- | --- |
| Five figures have to be there; a missing one is named | `xbrl_validation_matches_the_service`, `a_complete_xbrl_filing_validates` |

Pinned source: [rust/crates/calculations/tax_reporting/src/xbrl.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/xbrl.rs). Git blob `515166d5e1e9c22819026608681c3b5b5666d953`.

**Observed at the pin.** generate assembles supplied concepts plus caller stamp, validating required concept presence and error-derived status.

**Implementation and preservation contract.** Retain envelope and limited checks; not actual taxonomy validity, balance, or filing.

**Acceptance and floor.** Omit a required concept and get nonpassing status; caller timestamp retained separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax_reporting/src/xbrl.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/xbrl.rs). Start at the pinned review anchor **struct FinancialConcept**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 515166d5e1e9c22819026608681c3b5b5666d953): XBRL generation takes a request and explicit generated-at timestamp.

Proposed qualified behavior: Seal taxonomy/context/units and edition; a valid encode result never implies regulator acceptance or payment.

Revision 48 source observation at 2187ba166dcc (blob 515166d5e1e9c22819026608681c3b5b5666d953): Compatibility validates five concepts.

Proposed protected behavior: Require exact taxonomy version, contexts, units, uniqueness, coverage and independent publication/filing receipt.

Revision 23 source observation at 2187ba166dcc (blob 515166d5e1e9c22819026608681c3b5b5666d953): generate builds facts and uses missing_concepts to assign valid or invalid; this does not show authority acceptance.

Proposed protected behavior: For qualified output require pinned taxonomy digest, independently verified contexts, units, dates, precision and applicable validation gates. Generated, validated, approved, delivered and externally accepted must remain distinct. Amendments create a separately authorized edition.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax_reporting/src/xbrl.rs:11` (`pub struct FinancialConcept {`): Fact record contains context, unit and decimals in addition to concept and value.

Reconciliation rule: Generated facts retain independent source context and unit provenance; a concept appearing in an artifact does not prove external receipt.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax_reporting/src/xbrl.rs
   ↓
authorized domain or financial reader
```

# Scalability

No semantic limit is imposed on record count, amount precision or legitimate financial activity by this design. Existing limits remain visible compatibility behavior; meter calculation work and evidence materialization explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Reject unknown currency, incomplete basis and unsupported conversion instead of substituting zero or a fixed rate.

# Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Carry scoped original ID, committed source version, exact quantity/unit or decimal/currency, and separate typed evidence for each owner effect.

Protected representation: Keep immutable artifact digest and report edition, exact decimals and independent validation receipts; no full sensitive return in diagnostics.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Two equal-valued facts with different context identifiers remain distinguishable; generated artifact retains both and external status unknown.

Proposed acceptance IDs TFX04, TFX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC03, TC11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TX06, TX09, TX18 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0835 · rust/crates/calculations/tax_reporting/src/xbrl.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/xbrl.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/xbrl.rs.md)

Source Git blob: 515166d5e1e9c22819026608681c3b5b5666d953. Companion SHA-256: 717b9f1ffa92cd78e1d7ed963b6573fe24f1ce2b70e1946fbae2c8d2393e4b97.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/Cargo.toml): vimbai_tax_reporting. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct FinancialConcept, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/xbrl.rs#L11)
- [fn new, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/xbrl.rs#L20)
- [fn in_context, L30](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/xbrl.rs#L30)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
