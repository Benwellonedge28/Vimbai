# Operational loss proxy

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

| Rule | Where it is tested |
| --- | --- |
| Capital covers 2.5 times the largest loss, and the risk-weighted assets are 12.5 times that. Until 2026-12-26 those were called capital | `capital_covers_the_largest_loss_and_the_weighted_assets_are_more` |
| Three red indicators raise the rating | `three_red_indicators_raise_the_rating` |
| An indicator without a value says `NOT_SENT`, and an unreadable loss is refused. Until 2026-12-26 both counted as 0, and the indicator was green | `an_indicator_without_a_value_is_not_green_and_an_unreadable_loss_is_refused` |
| A loss without an amount is refused, since 2026-12-27 | `a_loss_without_an_amount_is_refused_and_not_free` |

Pinned source: [rust/crates/calculations/market_risk/src/operational.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/market_risk/src/operational.rs). Git blob `3faae8a8a2d4e265ec9d12f4e1a04644b1d3940c`.

**Observed at the pin.** assess models VaR max loss times2.5 and capital times12.5; indicator flags use inclusive green/amber and do not use red threshold input.

**Implementation and preservation contract.** Preserve fixed model assumptions without presenting them as fitted estimates or approved capital.

**Acceptance and floor.** Loss100 gives250/3125; changing only red threshold unchanged; inclusive boundaries independently.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/market_risk/src/operational.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/operational.rs). Start at the pinned review anchor **fn number**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/market_risk/src/operational.rs:13` (`fn number(`): The operational risk calculation declares a numeric input extraction helper.

Revision 41 source observation at 2187ba166dcc (blob 3faae8a8a2d4e265ec9d12f4e1a04644b1d3940c): Loss estimate is max loss times 2.5; legacy red threshold is unused.

Proposed protected behavior: Publish heuristic and fitted results under distinct method IDs; no validated capital requirement without complete authorized evidence and independent interpretation.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Keep absent or invalid numeric inputs distinct from zero in documented calculation metadata; no default numeric output may claim complete input evidence.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/market_risk/src/operational.rs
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

Versioned scoped IDs, exact decimal quantities/Money and units, immutable calculation or observation cuts, typed result status and evidence references; legacy encoding remains distinct.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Give three mock numeric fields as explicit zero, absent and malformed string; output provenance distinguishes states and only first is known zero.

Proposed acceptance IDs IV09, IV10 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0772 · rust/crates/calculations/market_risk/src/operational.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/operational.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/operational.rs.md)

Source Git blob: 3faae8a8a2d4e265ec9d12f4e1a04644b1d3940c. Companion SHA-256: 8a4f48f19a4360af70234372dda25b807c76f6db2a401b8aebd84b3404e75cf4.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/Cargo.toml): vimbai_market_risk. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn number, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/operational.rs#L13)
- [fn assess, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/operational.rs#L22)
- [mod tests, L105](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/market_risk/src/operational.rs#L105)

Local test declarations located: 4; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
