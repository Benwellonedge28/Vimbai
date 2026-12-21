<!-- Scoped Notification Repository; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped notification repository contract for Notifications `isolation`. The pinned owner design declares `src/isolation/scoped_notification_repository.rs` at line 2183.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Carry scoped notification repository with the exact qualified isolation record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
current consent, authorization and channel policies
   ↓
Scoped Notification Repository
   ↓
recipient-qualified notification disclosure
~~~

# Scalability

No semantic limit is imposed on eligible scoped notification repository work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A recipient loses access after a report notification is staged. Cancel the send before disclosure, and do not reveal a title, attached history or recipient list. An authorized in-app inbox entry is not an external delivery. At this module boundary, assert: Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Carry scoped notification repository with the exact qualified isolation record. Do not infer another scope, source revision or owner outcome.
