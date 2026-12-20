<!-- Consent / consent verification binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped consent verification binding administrative record or status rule. Validate consent verification binding against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. Reading or changing local metadata is not permission to send, deliver, publish, or contact a provider.

# Invariants

Use current grants and scoped personal preferences, not group labels or legacy copies. Preserve audience and purpose; protected existence indicators and attachment metadata must not leak. Defensive checks use established providers and inert fixtures, no evasion or probe actions. Validate consent verification binding against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
current consent, authorization and channel policies
   ↓
Consent / consent verification binding
   ↓
Authorized internal review or read-only status consumer; source context: recipient-qualified notification disclosure
~~~

# Scalability

No semantic limit is imposed on eligible consent verification binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AudienceMismatch`, `RecipientUnverified`, `ConsentMissing`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `Scope`, `RecipientRef`, `PolicyEdition`, `ConsentRef`, `AuthDecision`, `PayloadRef`, `Purpose`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Validate consent verification binding against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
