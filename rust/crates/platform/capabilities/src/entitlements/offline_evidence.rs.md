<!-- Entitlements / offline evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the offline evidence contract for Capabilities `entitlements`. The planned target `src/entitlements/offline_evidence.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1529.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For offline evidence, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states.

# Integration

~~~text
separate Monetization facts, access policy and scoped context
   ↓
Entitlements / offline evidence
   ↓
owning operation's authority check
~~~

# Scalability

No semantic limit is imposed on eligible offline evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For offline evidence, carry original identity, edition and accepted checkpoint. Replay in the same scope using one incompatible source edition and verify the original qualified result is retained.
