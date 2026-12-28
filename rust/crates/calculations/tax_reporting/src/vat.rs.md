# VAT recovery estimate

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A VAT return: tax on sales less tax on purchases. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Tax is charged at the rate of each line, also on a line marked exempt. The caller has to send a rate of 0 for it | `vat_return_matches_the_service` |
| More tax on purchases than on sales is a refund | `a_refundable_period_moves_the_balance_to_the_refund_column` |
| Long amounts keep every digit | `a_long_amount_keeps_its_cent` |

Pinned source: [rust/crates/calculations/tax_reporting/src/vat.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax_reporting/src/vat.rs). Git blob `f3657575a83c2d99f12cfabf636f3b21d87532e6`.

**Observed at the pin.** prepare aggregates supplied sales standard/zero-rated/other treated exempt, tracks standard purchases and splits positive payable and negative refund.

**Implementation and preservation contract.** Preserve compatibility classifications without qualifying exemption/refund or submitting.

**Acceptance and floor.** Output20 input30 yields modeled payable0 refund10; preserve unknown category branch.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax_reporting/src/vat.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/vat.rs). Start at the pinned review anchor **const VAT_STANDARD_RATE**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob f3657575a83c2d99f12cfabf636f3b21d87532e6): prepare accepts a VatReturnRequest and returns computed figures.

Proposed qualified behavior: Keep input/output basis and exact direction trace, exclude anything not qualified and preserve mixed rate classes explicitly.

Revision 48 source observation at 2187ba166dcc (blob f3657575a83c2d99f12cfabf636f3b21d87532e6): VAT preparation separates output and input amounts.

Proposed protected behavior: Admit only approved eligible basis and credit, carry disallowed/unknown rows separately, freeze exact period snapshot.

Revision 23 source observation at 2187ba166dcc (blob f3657575a83c2d99f12cfabf636f3b21d87532e6): The compatibility implementation exposes a default standard rate and returns calculation projections.

Proposed protected behavior: Protected return computation receives already qualified rate and classification with exact amounts. Keep excluded, zero-rated, exempt and taxable treatments distinct. Preserve output tax, allowable input tax and evidence-backed adjustments independently; only the approved return process changes filing projection.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax_reporting/src/vat.rs:11` (`pub struct VatTransaction {`): Transaction record contains description, amount, rate and classification in distinct fields.

Reconciliation rule: Preserve original classification and recorded rate independently in imported drafts, and record unresolved disagreement rather than changing the source record.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax_reporting/src/vat.rs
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

Protected representation: Use signed exact amounts, transaction direction, source line IDs and rounding level; serialized legacy numeric output remains compatibility-only.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): A synthetic imported line has classification label A and a conflicting rate annotation; both originals remain attached and qualification is unresolved.

Proposed acceptance IDs TFX03, TFX09, TFX15 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC04, TC06, TC09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TX01, TX03, TX05, TX12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0834 · rust/crates/calculations/tax_reporting/src/vat.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/vat.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/vat.rs.md)

Source Git blob: f3657575a83c2d99f12cfabf636f3b21d87532e6. Companion SHA-256: d98ed2d64bfb850c6019796a43b9fbec674f2d23e5a518a3a05b4ccb888067f7.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/Cargo.toml): vimbai_tax_reporting. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const VAT_STANDARD_RATE, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/vat.rs#L8)
- [struct VatTransaction, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/vat.rs#L11)
- [fn new, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax_reporting/src/vat.rs#L20)

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Compare exact source cut and independent owner evidence; missing coverage is explicit. Verify stored artifact and current disclosure separately from generation or job signals.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
