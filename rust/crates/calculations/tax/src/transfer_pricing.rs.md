# Comparable-price heuristic

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Prices between related companies against outside prices. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Within 5% of the average is in order | `within_five_percent_is_compliant` |
| Further away it needs a review | `a_large_difference_requires_review` |
| Without outside prices it says there is nothing to compare with | `with_nothing_to_compare_with_it_says_so` |
| An outside row without a price is refused | `a_row_without_a_price_is_refused` |

Nothing outside this crate uses it yet; the address uses `service.rs`.

Pinned source: [rust/crates/calculations/tax/src/transfer_pricing.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/transfer_pricing.rs). Git blob `b7fa7eca3254f93e3465b0ffe9451188eb66b5a9`.

**Observed at the pin.** Subtracts average comparable price from transaction, strictly below5 percent of average marks in-band; missing comparable price falls back to transaction.

**Implementation and preservation contract.** Keep adjustment sign and fallback without independently qualified comparables or compliance determination.

**Acceptance and floor.** 102000 versus100000 in band; 105000 not; missing comparable field exercises fallback.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/transfer_pricing.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/transfer_pricing.rs). Start at the pinned review anchor **struct TransferPricingResult**, line 8; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob b7fa7eca3254f93e3465b0ffe9451188eb66b5a9): The module has a dedicated transfer_pricing function.

Proposed qualified behavior: Validate source scope, comparison period and qualified currency, label as analytic approach only with no compliance or approval assertion.

Revision 48 source observation at 2187ba166dcc (blob b7fa7eca3254f93e3465b0ffe9451188eb66b5a9): Comparator arithmetic is a separate module.

Proposed protected behavior: Record eligible comparable cut and method; insufficient comparables do not justify confirmed transfer pricing or posted adjustment.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/transfer_pricing.rs:8` (`pub struct TransferPricingResult {`): Source declares a transfer-pricing calculation result record separate from the calculation function.

Reconciliation rule: Persist calculation provenance independently from the underlying transaction reference and observed settlement; do not use model output as authoritative evidence.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/transfer_pricing.rs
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

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Record an illustrative model output for source transaction A; absent settlement evidence remains unknown and input A is not changed.

Proposed acceptance IDs TFX07, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC08, TC09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0825 · rust/crates/calculations/tax/src/transfer_pricing.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/transfer_pricing.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/transfer_pricing.rs.md)

Source Git blob: b7fa7eca3254f93e3465b0ffe9451188eb66b5a9. Companion SHA-256: 8433c9ff8ae750b57d7928e5a63cc29b1c6c46289d084c96ffd8f4f0f6596a85.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct TransferPricingResult, L8](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/transfer_pricing.rs#L8)
- [fn transfer_pricing, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/transfer_pricing.rs#L20)
- [mod tests, L54](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/transfer_pricing.rs#L54)

Local test declarations located: 3; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
