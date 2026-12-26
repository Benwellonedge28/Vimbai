# Synthetic interim statements

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A report before the year is over. Addresses `interim-reporting-prepare` (new), `interim-reporting-year-to-date` and
`interim-reporting-effective-tax-rate`.

| Rule | Where it is tested |
| --- | --- |
| The report is made of the figures of the books. Every company had sales of 2,500,000 a quarter before | `a_report_is_made_of_the_figures_of_the_books` |
| The balance sheet, the equity and the cash are checked against each other | `the_statements_are_checked_against_each_other` |
| What was not sent is named, and what needs it is null | `what_was_not_sent_is_named_and_not_made_up` |
| The periods add up to the year so far | `the_periods_add_up_to_the_year_so_far` |
| The tax rate is the one of the books; there is none without a profit, and no rate of the law is made up. It was 25% before | `the_tax_rate_is_the_one_of_the_books` |

Pinned source: [rust/crates/calculations/ifrs/src/interim.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ifrs/src/interim.rs). Git blob `19f9ff01d831183a91bb2d4ec722dc3612316101`.

**Observed at the pin.** prepare scales preset revenue with period number and builds fixed ratios; same current/YTD output and fixed cash200000; comparison balance sheet absent.

**Implementation and preservation contract.** Preserve compatibility output without promoting to ledger or filing evidence; year_to_date helper remains distinct.

**Acceptance and floor.** Period2 revenue twice period1; comparatives do not invent missing balance sheet; fixed net cash preserved as placeholder.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


---

## Candidate 103: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/calculations/ifrs/src/interim.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/interim.rs). Start at the pinned review anchor **const PERIOD_REVENUE**, line 11; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/calculations/ifrs/src/interim.rs:17` (`pub struct InterimPeriod {`): The module declares an InterimPeriod type distinct from interim report request and result.

Revision 58 source observation at 2187ba166dcc (blob 19f9ff01d831183a91bb2d4ec722dc3612316101): The crate isolates interim calculations.

Proposed qualified behavior: Retain incomparable or missing periods and qualification status across cut changes, and never rewrite an approved prior period.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: An interim-period value retains exact period coordinates and basis separately from calculation timestamp; period identity cannot be derived from display month alone.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/calculations/ifrs/src/interim.rs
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

File-specific proposed acceptance (NotRun): Use two mock periods with identical label but different date boundaries; calculations retain respective period IDs and distinct provenance.

Proposed acceptance IDs ASR08, ASR11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F0759 · rust/crates/calculations/ifrs/src/interim.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/interim.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/interim.rs.md)

Source Git blob: 19f9ff01d831183a91bb2d4ec722dc3612316101. Companion SHA-256: 0fc7aa1182df403b01127e4168b856eacfd8fb8455e6aa7a0e0c09efbd326b0c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/Cargo.toml): vimbai_ifrs. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const PERIOD_REVENUE, L11](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/interim.rs#L11)
- [const COMPARATIVE_REVENUE, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/interim.rs#L12)
- [const WEIGHTED_AVERAGE_SHARES, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/calculations/ifrs/src/interim.rs#L13)

Local test declarations located: 9; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Record the actual caller and current accepted input, return type and side effects for this file-specific anchor. Validate compatible result and a bounded refusal case before any replacement.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
