# Merger compatibility estimates

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `merger-valuation-value`.

| Rule | Where it is tested |
| --- | --- |
| Three proxies from the equity, named as such in `basis` (B103-27-A) | `what_to_offer` |
| The return for one, two and three years needs `exit_values` (B103-27-B) | `a_return_needs_to_know_what_the_target_will_be_worth` |
| No earnings, no multiple and no praise | `a_target_without_earnings_gives_no_multiple_and_no_praise` |
| Every digit; a wrong amount is refused | `a_large_target_keeps_its_cents_and_a_wrong_one_is_refused` |

Pinned source: [rust/crates/calculations/capital_valuation/src/merger.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/capital_valuation/src/merger.rs). Git blob `fa9b217b88cc6006eac5be4487af451f1b3fa4e2`.

**Observed at the pin.** Uses fixed valuation multiples and weights; horizon IRRs scale ratio, accretion compares equity per revenue instead of EPS.

**Implementation and preservation contract.** Retain compatibility and guard labels, not actual valuation, compounded IRR, or execution.

**Acceptance and floor.** Target equity100 premium20 percent yields110/120/90 and weighted110; zero EBITDA/revenue separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Batch 103 readiness rider: Label merger methods for what they calculate

[Review scope](../../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fa9b217b88cc6006eac5be4487af451f1b3fa4e2`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Calculations owns declared valuation arithmetic; Finance owns valuation evidence acceptance.

**Typed input and preconditions:** Exact Amounts, dated Assumptions, MethodRevision, optional independent DCF and comparable evidence.

**Required result:** Persist output MethodClass Proxy unless supported inputs and declared true-method evidence exist. Exact decimal proxy money remains exact; label assumptions and output basis.

**Failure/no-effect boundary:** A field named DCF or IRR is not proof of those methods. Do not auto-approve any deal or write accounting values.

**Acceptance cases (NotRun):**

- B103-27-A: Exact target-equity proxy 400 × 1.1 returns 440 labelled EquityMultipleProxy.
- B103-27-B: Missing dated cash flow schedule blocks DCF qualification even though legacy 440 exists.


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/capital_valuation/src/merger.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/merger.rs). Start at the pinned review anchor **fn r2**, line 25; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/capital_valuation/src/merger.rs:25` (`fn r2(`): The merger calculation module defines a two-decimal result rounding helper.

Revision 58 source observation at 2187ba166dcc (blob fa9b217b88cc6006eac5be4487af451f1b3fa4e2): Value function and JSON adapter are separate.

Proposed qualified behavior: Bind before/after scopes, valuation dates and rate provenance; no transfer or consolidation effect from estimate.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve exact scenario labels as user-supplied metadata and distinguish calculation output representation from independently accepted commercial records; same rounded value is not equivalence evidence.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/capital_valuation/src/merger.rs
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

Encode versioned asset or component identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

Preserve Common exact values, currency, basis and evidence IDs; distinguish zero, absent, invalid and withheld.

# Testing

File-specific proposed acceptance (NotRun): Compare two synthetic merger calculation outputs with matching rounded field but different scenario references and source editions; preserve both and no accepted commercial result.

Proposed acceptance IDs ASR03, ASR06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0699 · rust/crates/calculations/capital_valuation/src/merger.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/merger.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/merger.rs.md)

Source Git blob: fa9b217b88cc6006eac5be4487af451f1b3fa4e2. Companion SHA-256: 8c1cf744f92fa3d6ddf22766e622c3567038d2bacfb547a55d65b10874706724.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/Cargo.toml): vimbai_capital_valuation. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn r2, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/merger.rs#L25)
- [fn rate, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/merger.rs#L29)
- [fn r4, L33](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/capital_valuation/src/merger.rs#L33)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Check item/unit and authorized layer/currency provenance against exact owner snapshots. Verify whether effect is computation only or qualified movement; no inferred financial posting.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
