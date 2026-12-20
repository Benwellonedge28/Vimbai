<!-- Administrative history / legacy actor provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns the legacy actor provenance contract for Admin `administrative_history`. The planned target `src/administrative_history/legacy_actor_provenance.rs` appears in the [pinned master](../../ADMIN-DESIGN.md) at source line 2110.

# Does not own

This file does not own identity, Book grants, security or ledger policy, deployment execution, data plane records, regulated transactions or arbitrary remote execution. No protected effect is executed here.

# Invariants

Record factual actor separately from requested-for label. An audit message or request receipt does not prove a deployment, grant or protected operation. No arbitrary payload execution. For legacy actor provenance, bind the administrative history interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect. This record is administrative status only. No deployment, restart, maintenance execution, feature enablement, or authority change follows from it.

# Integration

~~~text
authenticated actor and immutable result with authorized projection
   ↓
Administrative history / legacy actor provenance
   ↓
scoped audit, event bus and review
~~~

# Scalability

No semantic limit is imposed on eligible legacy actor provenance work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ActorMismatch`, `AuditEvidenceMissing`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `actor_ref`, `requester_ref`, `original_operation_id`, `receipt_ref`, `redaction_scope`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/administrative_history/legacy_actor_provenance.rs, use an isolated fixture for this contract: For legacy actor provenance, bind the administrative history interface to an approved scope and edition. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
