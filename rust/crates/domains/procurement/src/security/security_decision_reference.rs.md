<!-- Security Decision Reference completeness evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the security decision reference contract for Procurement `security`. The pinned owner design declares `src/security/security_decision_reference.rs` at line 2535.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Keep security decision reference scoped to its issuer, original recorded purpose and revision. Scope or authority cannot be inferred from a label, vendor submission or document existence.

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Security Decision Reference completeness evidence
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible security decision reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist. For this typed boundary: Compare a complete local synthetic observation with a second observation missing its required owner basis. Keep the original observed values for `ActorRef`, `RoleRef`, `ApprovalRef` distinct from the unqualified observation; do not flatten the difference to one success/default. Use a local synthetic fixture; observe no source writes.
