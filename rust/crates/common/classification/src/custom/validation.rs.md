## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built as files: a Book's own scheme is an edition in the `book` namespace; its first user is the groups of accounts.

# Ownership

This file owns the validation contract for Classification `custom`. The planned target `src/custom/validation.rs` appears in the [pinned master](../../CLASSIFICATION-DESIGN.md) at source line 726.


Exact planned placement: [pinned master](../../CLASSIFICATION-DESIGN.md) at source line 726; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication.

# Invariants

Historical reports keep original definitions. Local extensions cannot silently change a shared canonical code or apply outside their declared scope. For validation, keep independent source evidence, lineage and verification status. Valid syntax, supplier claims and partial matches never mark acceptance by themselves.

Reconciliation rule: Custom classification records retain scope and required scheme version.

# Integration

```text
versioned scheme definitions and permitted local extensions
   ↓
validation
   ↓
historical reports and scoped profile views
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EditionUnavailable`, `ExtensionOutOfScope`, `ConflictingEffectiveInterval`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_edition`, `effective_interval`, `recorded_at`, `local_extension_id`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): A label matches existing category but schema scope differs; reject implicit substitution and preserve candidate reference.

Apply [L03](../../CLASSIFICATION-ACCEPTANCE-172.md#l03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
