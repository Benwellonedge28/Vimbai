<!-- Evidence / authorisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the authorisation contract for Capabilities `evidence`. The planned target `src/evidence/authorisation.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1021.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated by this companion.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For authorisation, use current scoped authority and explicit policy edition; cached or commercial status cannot broaden rights. Redact private details in failure and diagnostics. This boundary returns internal catalogue or qualification evidence only; descriptor presence, dependency availability, entitlement, authorization and owner execution are distinct.

# Integration

~~~text
separate Monetization facts, access policy and scoped context
   ↓
Evidence / authorisation
   ↓
owning operation's authority check
~~~

# Scalability

No semantic limit is imposed on eligible authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For authorisation, use current scoped authority and explicit policy edition; cached or commercial status cannot broaden rights. The latter must retain prior qualified state and cannot grant authority.
