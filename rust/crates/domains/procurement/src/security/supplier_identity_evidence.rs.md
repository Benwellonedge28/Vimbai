<!-- Supplier Identity Evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the supplier identity evidence contract for Procurement `security`. The pinned owner design declares `src/security/supplier_identity_evidence.rs` at line 2527.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Qualify supplier identity evidence with current authority, independently approved criteria and exact revision. A proposal or ranking cannot create an award, order or new access.

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Supplier Identity Evidence
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible supplier identity evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist. For the supplier identity evidence boundary, assert the named invariant without changing owner state; record missing coverage separately.
