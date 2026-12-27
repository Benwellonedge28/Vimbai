# periods/calendar.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The rule of a Book is read by `configuration/financial_year.rs` of the Books crate, and its years are worked out by `vimbai_calendar`.

<!-- Accounting calendar contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the `periods/calendar` Accounting contract for the close or protected posting validator. Planned source: `rust/crates/domains/accounting/src/periods/calendar.rs`, listed in the pinned Accounting design. This source is not implemented at the pinned commit.

# Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities; no external dispatch, physical control, or financial effect.

# Invariants

Resolve exact fiscal calendar and locale/time boundary with stable period IDs. Group qualification: Stale open state cannot qualify a later protected posting.

# Integration

~~~text
governed fiscal state and economic effective facts
   ↓
Accounting calendar contract
   ↓
close or protected posting validator
~~~

# Scalability

No semantic limit is imposed on eligible scoped `periods` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

# Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

# Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

# Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

# Serialization

Carry CalendarEdition, PeriodId, ExpectedState, OwnerDecision with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

# Testing

**Proposed; NotRun.** ACC102-12 (NotRun). Given: An open-period validation is completed before a concurrent close commits a newer period state. Expected: Protected write checks current version, declines stale request, and preserves original effective date; any adjustment needs explicit decision. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped calendar evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
