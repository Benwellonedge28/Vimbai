<!-- Descriptor Trust; planned design only, no implementation claimed. -->

# Ownership

This file owns the descriptor trust contract for Capabilities `security`. The planned target `src/security/descriptor_trust.rs` is declared in its pinned owner design, line 2080.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For descriptor trust, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness.

# Integration

~~~text
separate Monetization facts, access policy and scoped context
   ↓
Descriptor Trust
   ↓
owning operation's authority check
~~~

# Scalability

No semantic limit is imposed on eligible descriptor trust work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Active premium and ready provider with revoked Book role still cannot act or disclose protected metadata; pending approval does not grant execution. In the descriptor trust projection, verify the scoped outcome specified in Invariants without assigning a new authoritative state.
