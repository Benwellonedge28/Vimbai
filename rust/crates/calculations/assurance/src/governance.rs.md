# Governance scoring coverage

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Four checks on how a company is governed. Numbers of people are whole numbers, and shares of them are exact.

| Rule | Where it is tested |
| --- | --- |
| The score is the part that is met of the checks that were made | `one_gap_scores_two_of_the_three_that_were_checked` |
| A part of a director is refused | `a_part_of_a_director_is_refused` |
| The audit committee passes only when all its members are independent. Without `independent_members` it is listed in `areas_not_checked`. Until 2026-12-26 it always passed | `the_audit_committee_passes_only_when_it_was_looked_at` |
| A number that was not sent is not checked, and is null. Until 2026-12-27 a missing tenure was five years, and missing directors failed the check | `what_was_not_sent_is_not_checked_and_not_made_up` |

Pinned source: [rust/crates/calculations/assurance/src/governance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/governance.rs). Git blob `7a7252b656ee066696e8d2e7787b84127921f330`.

**Observed at the pin.** assess scores four metrics; thresholds for independence/diversity inclusive0.3; two board failures can repeat label; committee independence asserted not evidenced.

**Implementation and preservation contract.** Preserve percentage and legacy labels; asserted flag cannot certify regulatory or internal compliance.

**Acceptance and floor.** 0.3 versus below, three of four75 percent, and duplicate Board Composition labels, with no implied evidence.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/assurance/src/governance.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/governance.rs). Start at the pinned review anchor **fn round2**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/assurance/src/governance.rs:12` (`fn round2(`): The governance assessment module defines a rounding helper for its numerical outputs.

Revision 54 source observation at 2187ba166dcc (blob 7a7252b656ee066696e8d2e7787b84127921f330): The result includes rounded independence ratio and diversity values derived from supplied inputs.

Proposed protected behavior: Use versioned eligibility and policy, and keep governance score separate from engagement-specific conflict declarations and signoff.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Store output scale and numeric representation separately from source observation identity and independently reviewed governance result; a formatted number supplies neither.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/assurance/src/governance.rs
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

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Provide mock governance records G1 and G2 with equal display measure, one missing observation source; retain separate identities and qualification unresolved for missing source.

Proposed acceptance IDs ASX04, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0677 · rust/crates/calculations/assurance/src/governance.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/governance.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/governance.rs.md)

Source Git blob: 7a7252b656ee066696e8d2e7787b84127921f330. Companion SHA-256: 5fd49fdb17b3edb9e47f8565f1f83fbab64d03967ad6114942db19ddc1c962b1.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/Cargo.toml): vimbai_assurance. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round2, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/governance.rs#L12)
- [fn metric, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/governance.rs#L16)
- [fn assess, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/governance.rs#L26)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
