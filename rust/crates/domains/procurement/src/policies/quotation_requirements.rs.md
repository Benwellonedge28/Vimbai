<!-- Quotation requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the quotation requirements contract for Procurement `policies`. The pinned owner design declares `src/policies/quotation_requirements.rs` at line 669.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Qualify quotation requirements with current authority, independently approved criteria and exact revision. A proposal or ranking cannot create an award, order or new access.

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Quotation requirements
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible quotation requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Original named scenario: An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist. Module-only assertion: A quoted revision R1 and a changed R2 remain distinct without making the newer quote eligible solely because the older record was approved.
