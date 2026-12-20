<!-- Entitlements / entitlement reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the entitlement reference contract for Capabilities `entitlements`. The planned target `src/entitlements/entitlement_reference.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1523.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For entitlement reference, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Never transfer commercial entitlement across Books or treat expiry as revocation of authorized local records. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states.

# Integration

~~~text
separate Monetization facts, access policy and scoped context
   ↓
Entitlements / entitlement reference
   ↓
owning operation's authority check
~~~

# Scalability

No semantic limit is imposed on eligible entitlement reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For entitlement reference, resolve stable Book/profile and plan edition and effective interval, plus observed decision kind. Repeat the valid fixture with the same display label but a revoked or unrelated scope; neither existence nor private metadata may leak.
