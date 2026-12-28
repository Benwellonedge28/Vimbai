## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built: no published scheme is bundled. Each one waits for its licence to be checked and its edition to be read in, an open question for the owner.

# Ownership

This file owns the national contract for Classification `standards/education`. The planned target `src/standards/education/national.rs` appears in the [pinned master](../../../CLASSIFICATION-DESIGN.md) at source line 671.


Exact planned placement: [pinned master](../../../CLASSIFICATION-DESIGN.md) at source line 671; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own accounting chart rules, authorizations, jurisdiction policy, commodity ownership or source dataset publication.

# Invariants

Historical reports keep original definitions. Local extensions cannot silently change a shared canonical code or apply outside their declared scope. For national, bind approved publisher or competent owner, scope, effective interval and evidence. Publication alone creates no legal, commercial or reporting permission.

Reconciliation rule: National scheme descriptors remain scoped to their issuing dataset, not assumed universal equivalences.

# Integration

```text
versioned scheme definitions and permitted local extensions
   ↓
national
   ↓
historical reports and scoped profile views
```

Preserve original scoped source and exact evidence; identified, sourced, mapped, approved, and independently qualified are distinct.

# Scalability

No semantic limit is imposed on eligible national work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EditionUnavailable`, `ExtensionOutOfScope`, `ConflictingEffectiveInterval`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scheme_edition`, `effective_interval`, `recorded_at`, `local_extension_id`, `as_of`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Two synthetic country scheme entries share label Level A; retain separate scheme IDs without equivalence.

Apply [L03](../../../CLASSIFICATION-ACCEPTANCE-172.md#l03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
