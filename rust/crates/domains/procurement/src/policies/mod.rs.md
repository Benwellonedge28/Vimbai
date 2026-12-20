<!-- Policies interface boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the scoped policies public surface, including applicability.rs, approval_requirements.rs, competition_requirements.rs, exceptions.rs, expenditure_controls.rs, matching_tolerances.rs, policy.rs, policy_reference.rs, policy_version.rs, procurement_method.rs. The pinned owner design declares `src/policies/mod.rs` at line 660.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Expose the mapped child interfaces: `applicability.rs`, `approval_requirements.rs`, `competition_requirements.rs`, `emergency_requirements.rs`, `exceptions.rs`, `expenditure_controls.rs`, `matching_tolerances.rs`, `policy.rs`, `policy_reference.rs`, `policy_version.rs`, `procurement_method.rs`, `quotation_requirements.rs`, `resolution.rs`, `supplier_eligibility.rs`. Importing does not submit a bid, order, approve, dispatch or accept goods.

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Policies interface boundary
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible policies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist. For policies, use the following isolated fixture assertion: Import the named documented public surface for applicability.rs, approval_requirements.rs, competition_requirements.rs, exceptions.rs, expenditure_controls.rs, matching_tolerances.rs, policy.rs, policy_reference.rs, policy_version.rs, procurement_method.rs in a synthetic fixture. Observe no owner effects from import. The actual case call returns a typed result under its original scope without substituting missing owner evidence.
