<!-- Funding Gap; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/funding/funding_gap.rs` responsibility in the pinned owning design. Compare qualified required versus available funding in comparable units at cut, listing unknown availability separately. The planned target `src/funding/funding_gap.rs` is declared in its pinned owner design, line 1386.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Compare qualified required versus available funding in comparable units at cut, listing unknown availability separately. Require exact Project/Book scope and applicable `AuthorityRef, BookScope, Amount, MoneyUnit, EvidenceRevision`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Approved budget or funding references and observed owner evidence
   ↓
Funding Gap
   ↓
Qualified budget/funding view and exception
~~~

# Scalability

No semantic limit is imposed on resource histories, attachments or scope. Use bounded pages or work budgets with a versioned cut. Partial data cannot yield an unqualified readiness state.

# Determinism

Keep exact Common values and units, pinned revisions and explicit cutoffs. Use stable keys and approved tie-breaks; inferred identity from display names or coincident totals is not deterministic qualification.

# Resource safety

Use safe Rust, bounded buffers, revocable access and resumable scoped workflows. Release uncommitted provisional reservations after controlled cancellation; reconcile prior uncertain commits by original operation identity.

# Errors

Distinguish `AuthorityMismatch, MixedCurrencies or UnverifiedAvailability`, stale revision, invalid evidence and denied scope. Do not map unknown values to zero or missing attachments to acceptance.

# Serialization

Version the applicable `AuthorityRef, BookScope, Amount, MoneyUnit, EvidenceRevision` using exact Common typed units/amounts and purpose-limited references. Preserve absent, explicit null and zero and distinguish date-of-observation from acceptance and use. Do not duplicate confidential role or payroll details.

# Testing

**Proposed; NotRun.** Original suite case: An approved USD 100 funding allocation with USD 60 independently accepted and USD 40 conditional is not USD 100 of available cash. A pending spending request does not post expenditure. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Compare qualified required versus available funding in comparable units at cut, listing unknown availability separately.
