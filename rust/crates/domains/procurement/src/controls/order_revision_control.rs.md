<!-- Procurement order revision control contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the order revision control contract for Procurement `controls`. The planned target `src/controls/order_revision_control.rs` appears in the pinned master at source line 1930.

# Does not own

This file does not own Purchasing order execution, Inventory movement, Budgeting consumption, Accounting recognition, Ledger posting, supplier payments or legal compliance decisions; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Use separate scoped request, review and approval evidence against exact revision. Retain sealed or private record details, including existence metadata, under current authorization. Evidence checks do not imply legal compliance or operating effectiveness. Preserve qualified original order revision control, source history and effective scope. Stop promotion on ambiguity and disclose completeness explicitly

# Integration

~~~text
governed procurement policy and current scoped actor
   ↓
Procurement order revision control contract
   ↓
review and minimum-necessary disclosure
~~~

# Scalability

No semantic limit is imposed on eligible order revision control work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `DecisionStale`, `DisclosureDenied`, `EvidenceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `ActorRef`, `RoleRef`, `Scope`, `Purpose`, `PolicyRevision`, `RequestRevision`, `ApprovalRef`, `EvidenceStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): An approval for order revision R1 does not authorize different prices or quantity R2. Viewer access revoked after export prep prevents disclosure even if bytes exist. Check the archived order revision control invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
