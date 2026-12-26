# Evidence flags and thresholds

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Whether the evidence of an audit is enough and fits. It counts whole items; the score is answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| 70% of the items must be enough and 80% must fit | `two_of_three_flags_each_fails_both_thresholds` |
| An item without a mark counts as no | `missing_flags_count_as_no_rather_than_as_silence` |

Pinned source: [rust/crates/calculations/assurance/src/evidence.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/evidence.rs). Git blob `6a88db757c7ea384acc7f733691bfaf40b26dace`.

**Observed at the pin.** evaluate counts flags over nonempty list, inclusive 70 percent sufficient and 80 percent appropriate. Evidence types keep first-seen order; required types/reliability factors unused.

**Implementation and preservation contract.** Keep outputs and explicitly separate flag aggregation from provenance verification or factor coverage.

**Acceptance and floor.** Ten items with 7 sufficient and 8 appropriate reach thresholds; empty set fails; repeated type appears once in arrival order.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/assurance/src/evidence.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/evidence.rs). Start at the pinned review anchor **fn round2**, line 14; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/assurance/src/evidence.rs:25` (`pub fn evaluate(payload: &Value) -> Result<Value, String> {`): The evidence module exposes an evaluation function over caller-supplied input payload.

Revision 54 source observation at 2187ba166dcc (blob 6a88db757c7ea384acc7f733691bfaf40b26dace): Metadata flags default to false and reliability is rounded.

Proposed protected behavior: Give absent attestation its own classification; resolve authenticity, current access and coverage independently before scoring can be cited as a method output.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: A numerical evidence assessment preserves item identities, declared criteria and snapshot references and cannot stand for independently verified artifact bytes.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/assurance/src/evidence.rs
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

File-specific proposed acceptance (NotRun): Evaluate mock evidence items E1 and E2 with equal assessment values and one missing artifact reference; preserve both and incomplete evidence qualification.

Proposed acceptance IDs ASX03, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0675 · rust/crates/calculations/assurance/src/evidence.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/evidence.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/evidence.rs.md)

Source Git blob: 6a88db757c7ea384acc7f733691bfaf40b26dace. Companion SHA-256: 769b0a9da06b8dd41b0e046e2f4d56f72259bea4a4569249d96c3e3292e6b1f6.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/Cargo.toml): vimbai_assurance. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round2, L14](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/evidence.rs#L14)
- [fn string, L18](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/evidence.rs#L18)
- [fn evaluate, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/evidence.rs#L25)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
