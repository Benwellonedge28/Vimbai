<!-- Retention / evidence dependency; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped evidence dependency administrative record or status rule. Validate evidence dependency against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. Reading or changing local metadata is not permission to send, deliver, publish, or contact a provider.

# Invariants

An inbox record is owned by its qualified recipient. Read, archive, delete and retained evidence are different effects. Do not expose another recipient's count, record or protected payload through pagination, diagnostics or cache. Validate evidence dependency against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
scoped per-recipient records and current authorization
   ↓
Retention / evidence dependency
   ↓
Authorized internal review or read-only status consumer; source context: private inbox views and audit evidence
~~~

# Scalability

No semantic limit is imposed on eligible evidence dependency work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecipientMismatch`, `RetentionHeld`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `RecipientId`, `Scope`, `ReadState`, `ArchiveState`, `RetentionPolicy`, `Snapshot`, `Cursor`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Validate evidence dependency against named owner and approved requirements; integrity, scope, authenticity and completeness are separate results. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
