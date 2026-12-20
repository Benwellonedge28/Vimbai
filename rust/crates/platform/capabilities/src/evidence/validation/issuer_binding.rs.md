<!-- Evidence / issuer binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the issuer binding contract for Capabilities `evidence/validation`. The planned target `src/evidence/validation/issuer_binding.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 1030.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For issuer binding, pin the evidence / validation record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
separate Monetization facts, access policy and scoped context
   ↓
Evidence / issuer binding
   ↓
owning operation's authority check
~~~

# Scalability

No semantic limit is imposed on eligible issuer binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/evidence/validation/issuer_binding.rs, use an isolated fixture for this contract: For issuer binding, pin the evidence / validation record, effective window and scope. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
