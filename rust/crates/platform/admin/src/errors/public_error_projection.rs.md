<!-- Public Error Projection; planned design only, no implementation claimed. -->

# Ownership

This file owns the public error projection contract for Admin `errors`. The pinned owner design declares `src/errors/public_error_projection.rs` at line 2782.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution.

# Invariants

Record factual actor separately from requested-for label. An audit message or request receipt does not prove a deployment, grant or protected operation. No arbitrary payload execution. For public error projection, bind the errors interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect.

# Integration

~~~text
authenticated actor and immutable result with authorized projection
   ↓
Public Error Projection
   ↓
scoped audit, event bus and review
~~~

# Scalability

No semantic limit is imposed on eligible public error projection work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActorMismatch`, `AuditEvidenceMissing`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `actor_ref`, `requester_ref`, `original_operation_id`, `receipt_ref`, `redaction_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An administrative request names a colleague as requester. Audit remembers the verified actor and separately the requested-for subject without claiming the colleague approved it. At the public error projection boundary, verify that for public error projection, bind the errors interface to an approved scope and edition. Record unfinished coverage separately.
