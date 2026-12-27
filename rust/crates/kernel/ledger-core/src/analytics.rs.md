# analytics.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

This file reads figures the caller sends and answers reports. It posts nothing and proves nothing; the design keeps it apart from the checks on an entry, and roadmap phase P17 moves each report to the crate that owns it. No crate calls it today.

| Rule | Where it is tested |
| --- | --- |
| A bill is in one age band, with its tax, and the bands add up to what is owed. It used to be counted in several | `each_bill_is_in_one_band_with_its_tax_and_the_bands_add_up` |
| Bills are paid oldest first, with their tax, while the cash lasts | `bills_are_paid_oldest_first_with_their_tax_while_the_cash_lasts` |
| A bill without a readable date is named; an amount that cannot be read is refused | `a_bill_without_a_date_is_named_and_one_without_an_amount_is_refused` |
| Days to collect come from the credit sales and the days that are sent, days overdue from the due date, and provisions from rates the caller sends. They used to be 45 days, 30 days and fixed rates for everybody | `the_days_to_collect_and_the_provision_come_from_what_was_sent` and `days_and_provisions_nobody_gave_the_figures_for_are_not_made_up` |
| A trial balance agrees to the last digit. It used to pass within a cent | `a_trial_balance_agrees_to_the_last_digit_or_not_at_all` |
| Debits and credits of a batch are counted by the accounts an entry names. They used to be the same sum | `a_batch_of_entries_is_counted_by_its_two_sides` |
| Gross margin takes off the cost of sales, interest cover uses the interest that was paid, and the cash ratio uses cash | `the_ratios_are_the_textbook_ones` |
| A ratio without its figures is null, its figures are named, and nothing is then called healthy | `a_ratio_without_its_figures_is_null_and_nothing_is_called_healthy` |

`py_round` and `with_id` are gone from here: rounding is `Money::round`, and `with_id` is in `rust/crates/common/src/lib.rs`.

**Contract:** TRUST6-107 · **Owner lane:** Ledger Core · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/kernel/ledger-core/src/analytics.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Keep legacy caller-data analytics read-only and separately versioned from exact proof. Cannot substitute a diagnostic for posting validation.

## Boundary and compatibility

Core owns exact journal validation, reversal rules and integrity primitives under the pinned responsibility split. Pure validation is not evidence of a committed writer effect. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AnalyticsNotAuthoritative for a claim of commit or equality. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-107-A1

A legacy diagnostic labels a fixture balanced; independent exact validator refuses unequal amounts and no posting results. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/kernel/ledger-core/src/analytics.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/analytics.rs). Start at the pinned review anchor **fn py_round**, line 30; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/kernel/ledger-core/src/analytics.rs:369` (`pub fn analyze_journal_entries(request: &Value) -> Value {`): The analytics module supplies a journal-entry calculation over a request value.

**Revision 99 repository observation** (Git blob `b298b8de2ad222e08d1151b7982ad1ecffc96e92`): analyze_general_ledger uses f64 ledgers and the strict variance below 0.01 rule for its compatibility label. analyze_journal_entries adds caller-supplied amounts into total_debits and assigns total_credits the identical total; Posted is counted from the supplied label.

**Proposed qualified behavior:** Preserve these outputs for legacy consumers and keep them advisory. Protected assurance must check independent canonical Money lines, scope and receipts. Never use analytics headings, equal display totals or supplied statuses as posting proof.

Revision 46 source observation at 2187ba166dcc (blob b298b8de2ad222e08d1151b7982ad1ecffc96e92): Ledger analytics contain study endpoints.

Proposed protected behavior: Never convert study output to posting or source of authoritative cash; require complete owner cut for protected reporting.

Do not infer posting, payment, ownership or completeness from equal values or a convenience status. File-specific preservation: Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

Reconciliation rule: Preserve exact input row identities and calculation provenance independently from displayed aggregate values; no calculation result supplies journal receipt.

# Integration

```text
typed financial facts and owner receipts
   ↓
rust/crates/kernel/ledger-core/src/analytics.rs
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

File-specific proposed acceptance (NotRun): Give mock input sets with equal aggregate figures but distinct row IDs; preserve distinct provenance and no posted-journal status.

Revision 99 proposed acceptance cases 06, 11 in the [owning design](../LEDGER-DESIGN.md) remain NotRun.

Proposed acceptance IDs ML06, ML13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Test exact values, an absent or invalid basis, and independent readback of any authoritative effect. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1612 · rust/crates/kernel/ledger-core/src/analytics.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/analytics.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/analytics.rs.md)

Source Git blob: b298b8de2ad222e08d1151b7982ad1ecffc96e92. Companion SHA-256: 719c0245ebb2bf4111546931951866d3b560f44d8a8b17f9bb8644551e016ca8.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/Cargo.toml): vimbai-ledger-core. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [fn py_round, L30](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/analytics.rs#L30)
- [fn r2, L41](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/analytics.rs#L41)
- [fn num, L45](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-core/src/analytics.rs#L45)

Local test declarations located: 10; not executed by this card.

### Implementation boundary

**Preserve:** Preserve deterministic exact semantics and caller independence; no financial effect from pure computation.

**Owner financial behavior:** Keep typed encodings, owner results and pure rules consumer-independent. Verify registered action and scope instead of adding a Book-name branch.

**Evidence required:** Prove the document/receipt belongs to the exact original operation, scope, amount/precision and effect owner. On an applicable write check durable before/after, duplicate and uncertainty under same ID; a successful response does not prove effect.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
