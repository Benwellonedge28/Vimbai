<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `book_context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `organisation_context.rs`, `partnership_context.rs`, `provenance.rs`, `validation.rs`, `version.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 431.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Registration, economic interest and permission to act are independent. Amendments must carry effective dates and approval evidence; overlapping terms are escalated. Expose the mapped local interfaces: `book_context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `organisation_context.rs`, `partnership_context.rs`, `provenance.rs`, `validation.rs`, `version.rs`. Merely importing the module performs no persistence, notification or payment. Keep the previously verified interfaces `book_context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `organisation_context.rs`, `partnership_context.rs`, `provenance.rs`, `validation.rs`, `version.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
accepted agreement edition and verified party roles
   ↓
Src Foundation composition boundary
   ↓
partnership registry and authority review
~~~

# Scalability

No semantic limit is imposed on eligible foundation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AgreementEditionConflict`, `RoleUnverified`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `agreement_id`, `edition`, `effective_interval`, `partner_role`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A partner holds 30 percent economic interest but has no current Book grant. The interest remains reportable by an authorized viewer and the partner receives no access. Exercise the composition with the verified neighboring interfaces `book_context.rs`, `effective_date.rs`, `identifiers.rs`, `invariants.rs`, `organisation_context.rs`, `partnership_context.rs`, `provenance.rs`, `validation.rs`, `version.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
