<!-- Policies / expiration policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the expiration policy contract for Notifications `policies/reliability`. The planned target `src/policies/reliability/expiration_policy.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 2817.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. No protected effect is executed here.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. For expiration policy, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
current consent, authorization and channel policies
   ↓
Policies / expiration policy
   ↓
recipient-qualified notification disclosure
~~~

# Scalability

No semantic limit is imposed on eligible expiration policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/policies/reliability/expiration_policy.rs, use an isolated fixture for this contract: For expiration policy, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
