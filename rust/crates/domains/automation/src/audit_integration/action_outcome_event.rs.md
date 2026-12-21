<!-- Automation action outcome event contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the action outcome event contract for Automation `audit_integration`. The planned target `src/audit_integration/action_outcome_event.rs` appears in the pinned master at source line 2088.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. For action outcome event, accept only an owned approved business capability with typed input. No arbitrary URLs, scripts, network probing, external contacts or unauthorized effects. Independently verify result status.

# Integration

~~~text
current owned permission and human decision evidence
   ↓
Automation action outcome event contract
   ↓
reviewed scoped action admission
~~~

# Scalability

No semantic limit is imposed on eligible action outcome event work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalExpired`, `ScopeDenied`, `PayloadChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ApprovalId`, `Scope`, `IntentRevision`, `ActorRef`, `PolicyEdition`, `Expiry`, `ReviewReceipt`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A signed-off inert draft has protected data, and recipient grant revokes before dispatch. Block any effect and suppress metadata; R1 approval cannot approve R2. Verify the action outcome event result tracks its own scoped evidence; an unavailable owner result stays unresolved.
