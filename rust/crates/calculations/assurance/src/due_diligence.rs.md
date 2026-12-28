# Due diligence heuristic

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A count of the risks of buying a company. Exact decimals; ratios are answered as text with four decimal places.

| Rule | Where it is tested |
| --- | --- |
| Each finding adds a fixed number of points | `findings_add_fixed_points` |
| A figure sent as text counts, and an unreadable one is refused. Before 2026-12-26 both were read as 0 | `a_figure_sent_as_text_counts_and_an_unreadable_one_is_refused` |
| A figure that was not sent is null and named in `missing_figures`. Without the main figures a low count is `NOT_ENOUGH_FIGURES`, not `LOW`. Until 2026-12-26 such a company was called profitable | `a_company_without_figures_is_not_called_profitable` |

Pinned source: [rust/crates/calculations/assurance/src/due_diligence.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/assurance/src/due_diligence.rs). Git blob `82e76cfe4ebc993b1128b394e7e96470353fd2f7`.

**Observed at the pin.** assess derives ratios and fixed points including negative margin20, debt ratio above0.7 adds15 and legal/regulatory items add5 each; bands strictly above25 and50; date echoed.

**Implementation and preservation contract.** Preserve exact thresholds and fallback labels. Heuristic input is not verified evidence or due diligence clearance.

**Acceptance and floor.** Exercise exactly25 and50 versus above, negative margin with legal count, and missing date with no clock minting.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-096-CALCULATIONS-COVERAGE.md).


---

## Candidate 104: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/assurance/src/due_diligence.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/due_diligence.rs). Start at the pinned review anchor **fn round4**, line 13; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/assurance/src/due_diligence.rs:13` (`fn round4(`): The due-diligence module declares a dedicated numeric rounding helper on calculated values.

Revision 54 source observation at 2187ba166dcc (blob 82e76cfe4ebc993b1128b394e7e96470353fd2f7): Ratios and fields can fall back to numeric zero; tests separate display rounding.

Proposed protected behavior: A missing denominator or statement version is unavailable, not zero risk; retain exact source amounts and link rounding only to presentation.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve raw input and precision policy distinctly when recording rounded calculation fields; no rounded equality may erase different underlying input representations.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/assurance/src/due_diligence.rs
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

File-specific proposed acceptance (NotRun): Two synthetic records with distinct source amounts that share a four-decimal display value retain their exact original input references and are not treated as the same evidence.

Proposed acceptance IDs ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0674 · rust/crates/calculations/assurance/src/due_diligence.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/due_diligence.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/due_diligence.rs.md)

Source Git blob: 82e76cfe4ebc993b1128b394e7e96470353fd2f7. Companion SHA-256: 28be8491801ce8ae8028326950bcc02dd7e2322075066acefdf9f39bdd08aca6.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/Cargo.toml): vimbai_assurance. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn round4, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/due_diligence.rs#L13)
- [fn metric, L17](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/due_diligence.rs#L17)
- [fn ratio, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/assurance/src/due_diligence.rs#L24)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
