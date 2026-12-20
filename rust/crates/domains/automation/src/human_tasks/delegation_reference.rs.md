<!-- Automation delegation reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the delegation reference contract for Automation `human_tasks`. The planned target `src/human_tasks/delegation_reference.rs` appears in the pinned master at source line 1408.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. Qualify delegation reference against current scoped entitlement, independent roles and immutable payload edition. Stale authorization cannot execute or expose private information.

# Integration

~~~text
current owned permission and human decision evidence
   ↓
Automation delegation reference contract
   ↓
reviewed scoped action admission
~~~

# Scalability

No semantic limit is imposed on eligible delegation reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalExpired`, `ScopeDenied`, `PayloadChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ApprovalId`, `Scope`, `IntentRevision`, `ActorRef`, `PolicyEdition`, `Expiry`, `ReviewReceipt`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A signed-off inert draft has protected data, and recipient grant revokes before dispatch. Block any effect and suppress metadata; R1 approval cannot approve R2. Verify the delegation reference result tracks its own scoped evidence; an unavailable owner result stays unresolved.
