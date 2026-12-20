<!-- Privacy / diagnostics redaction; planned design only, no implementation claimed. -->

# Ownership

This file owns the diagnostics redaction contract for Capabilities `privacy`. The planned target `src/privacy/diagnostics_redaction.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 2107.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Entitlement, visibility, technical availability and current authority are separately evaluated. Denial, stale evidence or outstanding approval cannot be elevated by a paid plan. For diagnostics redaction, accept only typed approved business capability inputs. No arbitrary payload execution, external destinations or effects. Confirm completion independently with the owning service. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
separate Monetization facts, access policy and scoped context
   ↓
Privacy / diagnostics redaction
   ↓
owning operation's authority check
~~~

# Scalability

No semantic limit is imposed on eligible diagnostics redaction work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityDenied`, `EntitlementMissing`, `ApprovalOutstanding`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `subject_ref`, `entitlement_ref`, `authority_ref`, `decision_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/privacy/diagnostics_redaction.rs, use an isolated fixture for this contract: For diagnostics redaction, accept only typed approved business capability inputs. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
