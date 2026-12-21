<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `authorisation.rs`, `configuration.rs`, `device.rs`, `entitlement.rs`, `evidence.rs`, `freshness.rs`, `identity.rs`, `issuer.rs`, `provenance.rs`, `provider.rs`, `resource.rs`, `runtime.rs`, `scope.rs`, `source.rs`, `tenancy.rs`, `verification_status.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 1011.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. Expose the mapped local interfaces: `authorisation.rs`, `configuration.rs`, `device.rs`, `entitlement.rs`, `evidence.rs`, `freshness.rs`, `identity.rs`, `issuer.rs`, `provenance.rs`, `provider.rs`, `resource.rs`, `runtime.rs`, `scope.rs`, `source.rs`, `tenancy.rs`, `validation/`, `verification_status.rs`. Importing has no payment, authority, activation or execution side effects. Expose each previously verified child interface only in its declared role: `authorisation.rs`, `configuration.rs`, `device.rs`, `entitlement.rs`, `evidence.rs`, `freshness.rs`, `identity.rs`, `issuer.rs`, `provenance.rs`, `provider.rs`, `resource.rs`, `runtime.rs`, `scope.rs`, `source.rs`, `tenancy.rs`, `verification_status.rs`. Importing the group dispatches no work.

# Integration

~~~text
separate Monetization facts, access policy and scoped context
   ↓
Src Evidence module boundary
   ↓
owning operation's authority check
~~~

# Scalability

No semantic limit is imposed on eligible evidence module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Active premium and ready provider with revoked Book role still cannot act or disclose protected metadata; pending approval does not grant execution. In a synthetic composition fixture, import each previously qualified child (`authorisation.rs`, `configuration.rs`, `device.rs`, `entitlement.rs`, `evidence.rs`, `freshness.rs`, `identity.rs`, `issuer.rs`, `provenance.rs`, `provider.rs`, `resource.rs`, `runtime.rs`, `scope.rs`, `source.rs`, `tenancy.rs`, `verification_status.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
