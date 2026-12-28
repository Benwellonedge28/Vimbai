# Treasury compatibility test suite

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Decimal places of currencies that are not in the list | `a_currency_missing_from_the_list_has_its_own_places_and_an_unknown_one_is_refused` |

The tests over the whole crate. Those of the options, the forecast, the forwards and the payments are in their own files.

Pinned source: [rust/crates/calculations/treasury_fx/src/tests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/treasury_fx/src/tests.rs). Git blob `641c10c83a4cd16d1c6c5447357ccb374f75b328`.

**Observed at the pin.** Parity fixtures cover conversion paths, target scale, rounding ties, legacy latest rate despite date, translation and hedge quirks.

**Implementation and preservation contract.** Keep fixed fixture baseline and separate actual execution, route qualification and live quote evidence.

**Acceptance and floor.** Run candidate tests for direct/inverse/cross, target rounding, date mismatch and hedge forward fallback as separately identifiable outcomes.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/treasury_fx/src/tests.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/tests.rs). Start at the pinned review anchor **fn currencies**, line 10; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/treasury_fx/src/tests.rs:10` (`fn currencies(`): The existing calculation tests include a currency fixture helper.

Revision 56 source observation at 2187ba166dcc (blob 641c10c83a4cd16d1c6c5447357ccb374f75b328): The crate has a dedicated tests module.

Proposed qualified behavior: Preserve compatibility fixtures while adding typed evidence/quote and no-dispatch checks for qualified paths; distinguish unit runs from owner integration runs.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Pin fixture currency catalogue identity and numeric representation edition, separating baseline compatibility from qualified external market observation.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/treasury_fx/src/tests.rs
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

File-specific proposed acceptance (NotRun): Run an isolated mock with two currency-catalogue fixture editions and equal displayed codes; keep edition references and no current external conversion observation claim.

Proposed acceptance IDs LQX10, LQX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0854 · rust/crates/calculations/treasury_fx/src/tests.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/tests.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/tests.rs.md)

Source Git blob: 641c10c83a4cd16d1c6c5447357ccb374f75b328. Companion SHA-256: a268e2b00f729656833d8ae7bed7022d8ffa760f306ac405b1ba554a3d767e98.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/Cargo.toml): vimbai_treasury_fx. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn currencies, L10](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/tests.rs#L10)
- [fn book, L43](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/tests.rs#L43)
- [fn direct_inverse_and_cross_rates, L70](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/treasury_fx/src/tests.rs#L70)

Local test declarations located: 83; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
