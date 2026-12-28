# Performance parity tests

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Tests of this crate.

| Rule | Where it is tested |
| --- | --- |
| Amounts sent as text, as numbers and unreadable | `an_amount_sent_as_text_is_read_and_one_that_cannot_be_read_is_refused` |
| Counts sent as text and with a fraction | `a_count_sent_as_text_is_read_and_a_fraction_is_refused` |
| Long amounts | `long_amounts_keep_every_digit` |

Pinned source: [rust/crates/calculations/performance_measures/src/tests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/performance_measures/src/tests.rs). Git blob `82fca7b88f2332549a67ad10b495ecbd999680b9`.

**Observed at the pin.** Tests cover six service fixtures, scorecard and hedge scale quirks, inclusive controls bands, profit unrounded, inventory method differences, NRV and spot fallback.

**Implementation and preservation contract.** Keep tests that pin compatibility including counterintuitive outcomes. Do not convert static presence of tests into a passing candidate.

**Acceptance and floor.** Run exact candidate test with isolation; report each named parity family and explicit failures rather than a claimed suite result.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/performance_measures/src/tests.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/tests.rs). Start at the pinned review anchor **fn scorecard_matches_the_service_including_its_scale_error**, line 17; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/performance_measures/src/tests.rs:17` (`fn scorecard_matches_the_service_including_its_scale_error`): The performance fixture explicitly preserves a named legacy scorecard scale behavior for compatibility testing.

Revision 55 source observation at 2187ba166dcc (blob 82fca7b88f2332549a67ad10b495ecbd999680b9): The crate has its own tests module containing unit cases.

Proposed qualified behavior: Keep expected snapshots and versioned thresholds; add scoped missing/zero, tie and approximation cases without replacing legacy checks.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Capture legacy scale as an explicit expected fixture property independently from a corrected qualified calculation contract; do not turn matched legacy response into validation of proposed semantics.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/performance_measures/src/tests.rs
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

Encode amounts with exact units and basis, and keep scoped revisions, evidence kinds and receipt states distinct.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Mock baseline scorecard response with known legacy scale versus independently labelled corrected scale; parity asserts baseline shape and records corrected feature qualification as NotRun.

Proposed acceptance IDs BPX10, BPX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0785 · rust/crates/calculations/performance_measures/src/tests.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/tests.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/tests.rs.md)

Source Git blob: 82fca7b88f2332549a67ad10b495ecbd999680b9. Companion SHA-256: 7cfd5f47a4863ba315d6c1a0400499ba3c7984f6777242e56d6c4c12ae08558e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/Cargo.toml): vimbai_performance_measures. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn scorecard_matches_the_service_including_its_scale_error, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/tests.rs#L17)
- [fn an_empty_perspective_scores_zero_and_a_low_overall_warns, L56](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/tests.rs#L56)
- [fn controls_matches_the_service, L87](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/performance_measures/src/tests.rs#L87)

Local test declarations located: 11; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
