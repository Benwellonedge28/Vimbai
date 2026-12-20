<!-- Approvals / segregation of duties; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped segregation of duties administrative record or status rule. Carry segregation of duties as an explicit approvals / methods record within approved scope, keeping planned, acknowledged and independently applied states separate.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects. No external action execution is within this companion.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. Carry segregation of duties as an explicit approvals / methods record within approved scope, keeping planned, acknowledged and independently applied states separate. This boundary outputs only a local administrative record, status or inert evidence reference. Retain rejection and stale decision as explicit states; no record is authority to run another operation.

# Integration

~~~text
current owned permission and human decision evidence
   ↓
Approvals / segregation of duties
   ↓
Authorized internal review or read-only status consumer; source context: reviewed scoped action admission
~~~

# Scalability

No semantic limit is imposed on eligible segregation of duties work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalExpired`, `ScopeDenied`, `PayloadChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ApprovalId`, `Scope`, `IntentRevision`, `ActorRef`, `PolicyEdition`, `Expiry`, `ReviewReceipt`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use inert fixtures to exercise this named rule: Carry segregation of duties as an explicit approvals / methods record within approved scope, keeping planned, acknowledged and independently applied states separate. Assert the allowed administrative output and a violating alternative without communications, posting or any external action.
