<!-- Notification Data Classification; planned design only, no implementation claimed. -->

# Ownership

This file owns the notification data classification contract for Notifications `privacy`. The planned target `src/privacy/notification_data_classification.rs` is declared in its pinned owner design, line 2147.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Preserve notification data classification with exact unit, scope, basis and time cutoff. Unknown or noncomparable inputs remain separate from verified zero.

# Integration

~~~text
current consent, authorization and channel policies
   ↓
Notification Data Classification
   ↓
recipient-qualified notification disclosure
~~~

# Scalability

No semantic limit is imposed on eligible notification data classification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A recipient loses access after a report notification is staged. Cancel the send before disclosure, and do not reveal a title, attached history or recipient list. An authorized in-app inbox entry is not an external delivery. In the notification data classification projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
