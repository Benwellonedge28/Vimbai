<!-- Policies / retention policy; planned design only, no implementation claimed. -->

# Ownership

This file owns the retention policy contract for Notifications `policies/governance`. The planned target `src/policies/governance/retention_policy.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 2826.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. No protected effect is executed here.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Apply explicit purpose and current audience controls to retention policy. Protected existence, aggregate and attachment metadata cannot leak after denial. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
current consent, authorization and channel policies
   ↓
Policies / retention policy
   ↓
recipient-qualified notification disclosure
~~~

# Scalability

No semantic limit is imposed on eligible retention policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/policies/governance/retention_policy.rs, use an isolated fixture for this contract: Apply explicit purpose and current audience controls to retention policy. Keep the source cut fixed while crossing this file’s configured time, scope, or work boundary; do not change already qualified history.
