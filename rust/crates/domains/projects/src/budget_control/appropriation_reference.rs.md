<!-- Appropriation reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped appropriation reference boundary. Verify Budgeting/Public Finance reference, instrument scope and approved period without establishing legal interpretation.

# Does not own

This file does not own contract changes, procurement obligations, workforce identity, inventory or equipment balances, transfers of custody/title, payroll, financial settlement, or journal entries. Consuming a reference does not transfer ownership.

# Invariants

Verify Budgeting/Public Finance reference, instrument scope and approved period without establishing legal interpretation. Require exact Project/Book scope and applicable `AuthorityRef, BookScope, Amount, MoneyUnit, EvidenceRevision`. Version approval and accepted operational evidence independently of proposed and forecast values. Treat individual facts as owner attestations only for the action and revision they cover.

# Integration

~~~text
Approved budget or funding references and observed owner evidence
   ↓
Appropriation reference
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

**Proposed; NotRun.** Exercise a qualified appropriation reference record followed by a minimal counterexample violating this rule: Verify Budgeting/Public Finance reference, instrument scope and approved period without establishing legal interpretation. Assert changed references only on the allowed branch and no extra owner effects after replay.
