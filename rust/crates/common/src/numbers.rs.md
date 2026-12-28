# Legacy numeric compatibility helpers

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

This file is gone. It rounded binary fractions, and nobody used it any more. Rounding is `numeric::rounding::quantize`, an amount in its currency is `monetary::conversion::quantize_amount`, and writing one out is `Money::to_every_place`. `REMOVED` in `rust/crates/common/src/compatibility/deprecated_exports.rs` keeps the old names and where each went.

Pinned source: [rust/crates/common/src/numbers.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/numbers.rs). Git blob `527a3822d8574b88cd0b90a815371336839bcd29`.

**Observed at the pin.** round_dp, money and python_float expose shared f64 rounding and textual compatibility behavior.

**Implementation and preservation contract.** Do not substitute these helpers for canonical exact ledger amounts. Preserve shared compatibility results rather than forking rounding in domains.

**Acceptance and floor.** Compare positive/negative ties, binary-float representation and exact Money alternative on a large synthetic decimal.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Legacy float rounding isolation

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `527a3822d8574b88cd0b90a815371336839bcd29`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns existing f64 compatibility helpers; Calculations owns qualified formula policy.

**Typed input and preconditions:** LegacyFloat or ExactDecimal, MethodVersion, Scale, RoundingMode and ResourceBudget.

**Required result:** Keep legacy rounding for legacy views. Under exact qualified policy, use decimal/rational input from source and round once at declared output boundary; trace if input was already quantized.

**Failure/no-effect boundary:** No financial authority consumes round_dp or money(f64) output as proof of exact input. No silently rewriting historical displayed values.

**Acceptance cases (NotRun):**

- B103-06-A: Exact 2.675 at scale 2 HalfEven produces 2.68 from text evidence regardless of host float behavior.
- B103-06-B: A legacy float containing 2.675 remains a compatibility value and cannot be promoted by formatting as text.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/common/src/numbers.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/numbers.rs). Start at the pinned review anchor **fn round_dp**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/common/src/numbers.rs:10` (`fn round_dp(`): The Common numbers module declares a decimal-place rounding helper.

Revision 46 source observation at 2187ba166dcc (blob 527a3822d8574b88cd0b90a815371336839bcd29): Several compatibility calculations share numeric helpers.

Proposed protected behavior: Never use compatibility floating round-trip as proof of exact equality or authorized rounding.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Record requested rounding scale and exact input representation separately from compatibility output, without assuming a displayed rounded value is original precision.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/common/src/numbers.rs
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

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Given synthetic input text 1.234567 and two scales, retain original text in both result provenance, expose respective rounded display values, and never replace original input.

Proposed acceptance IDs ML01, ML02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0873 · rust/crates/common/src/numbers.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/numbers.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/numbers.rs.md)

Source Git blob: 527a3822d8574b88cd0b90a815371336839bcd29. Companion SHA-256: 68e9e3caf8a3bf5c71bb9a092ac13f4462e5e0d2ce32ab6a3a8f61ae6665c1e2.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/Cargo.toml): vimbai_common. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round_dp, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/numbers.rs#L10)
- [fn money, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/numbers.rs#L18)
- [fn python_float, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/common/src/numbers.rs#L23)

Local test declarations located: 2; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: numbers.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## numbers.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `527a3822d8574b88cd0b90a815371336839bcd29`. Complete source inspected. D2 candidate; proposed interfaces, unclaimed local draft.

### Authority and current behavior
round_dp formats f64 then parses it, returning nonfinite values unchanged and falling back to original on parse failure. money fixes two decimals. python_float approximates Python narrative formatting. Tests pin binary rounding 2.675 -> 2.67, unlike exact Money 2.68. This module is not monetary authority.

### Proposed interfaces and algorithm
`ApproximationPolicy { max_output_digits, rounding_mode, revision }` validated against runtime budget; `round_approx(value, places, policy) -> Result<ApproximateValue, NumericError>` rejects nonfinite input and excessive projected formatting work before allocation; explicit binary input provenance, no implicit conversion to Money. `format_legacy_float` retains versioned narrative compatibility only, with finite checks and bounded output. Exact accounting delegates to Money and currency quantization, not `money(f64)`. Remove or deprecate misleading helper after all group accounting, risk, performance and tax callers classified. For exact inputs parse lexical decimal; for approximate model outputs preserve error metadata and require explicit approved valuation boundary before posting. Never promise Python parity without differential tests against pinned interpreter and documented exceptions.

### Integration and failure
No storage, clock or network dependency. Safe Rust; typed invalid/nonfinite/budget errors; deterministic diagnostics, no fallback to original value on failed operation. Policy supplied by consumer, no global mutable state. Test binary and decimal paths independently; migration preserves historical amounts and audits any correction.

### Acceptance criteria
1. Exact 2.675 rounds according to Money policy.
2. Legacy binary rounding stays isolated.
3. NaN and infinities rejected by checked interface.
4. Excessive precision rejected before allocation.
5. No silent parse fallback.
6. Currency precision is not fixed to two.
7. Approximate output cannot implicitly become a posting.
8. Pinned compatibility vectors cover signed zero and exponent formatting.
