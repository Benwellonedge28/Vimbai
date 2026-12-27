# Filing status and penalty exposure

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Which returns still have to be sent, and what being late costs. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Only a return that was not sent adds its penalty | `a_submitted_filing_does_not_add_its_recorded_penalty` |
| A return without a word about it is still to be sent | `a_filing_without_a_submitted_flag_is_pending` |
| With nothing left to send, the list holds one sentence | `nothing_outstanding_reads_as_a_sentence_not_an_empty_list` |
| A penalty nobody stated is null, and so is the total. Until 2026-12-27 it was nothing | `a_filing_without_a_submitted_flag_is_pending` |

A penalty that cannot be read is refused; it counted as 0 until 2026-12-26.

Pinned source: [rust/crates/calculations/tax/src/filings.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/filings.rs). Git blob `1d0b89c57eacc1e5b63dbaa23402785801d8e3a6`.

**Observed at the pin.** assess treats absent submitted as pending and sums outstanding penalties; all submitted emits a sentence instead of empty set.

**Implementation and preservation contract.** Keep sentinel and scope, no proof of actual filing or refund.

**Acceptance and floor.** Pending and submitted same penalty, only pending counted; all submitted returns sentinel.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/tax/src/filings.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/filings.rs). Start at the pinned review anchor **fn number**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Revision 60 source observation at 2187ba166dcc (blob 1d0b89c57eacc1e5b63dbaa23402785801d8e3a6): Public assess operates only on a supplied value.

Proposed qualified behavior: Differentiate input shape/coverage from external submission and accepted status; a calculated requirement isn't approval or regulator evidence.

Revision 48 source observation at 2187ba166dcc (blob 1d0b89c57eacc1e5b63dbaa23402785801d8e3a6): Compatibility outstanding penalties exclude submitted rows.

Proposed protected behavior: Require penalty issuer and as-of basis to claim an amount due; local submission status is not assessment relief.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Observed pinned source `rust/crates/calculations/tax/src/filings.rs:28` (`pub fn assess(payload: &Value) -> Result<Value, String> {`): Assessment defaults missing required filing array to empty and checks supplied submitted flags.

Reconciliation rule: Preserve missing obligation inventory as incomplete evidence, distinct from a confirmed empty inventory; submitted is not independent acceptance.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/tax/src/filings.rs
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

File-specific proposed acceptance (NotRun): Give absent inventory and a verified empty inventory; return incomplete for the first and empty for the second, without asserting regulator acceptance.

Proposed acceptance IDs TFX04, TFX09 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs TC03, TC06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]


---

## F0817 · rust/crates/calculations/tax/src/filings.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/filings.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/filings.rs.md)

Source Git blob: 1d0b89c57eacc1e5b63dbaa23402785801d8e3a6. Companion SHA-256: d351dcf7cf640a8a67fc0306d60b49c0fdb3c7d8ba894134a0f7e8f80f33e992.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/Cargo.toml): vimbai_tax. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn number, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/filings.rs#L11)
- [fn string_of, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/filings.rs#L19)
- [fn assess, L28](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/tax/src/filings.rs#L28)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
