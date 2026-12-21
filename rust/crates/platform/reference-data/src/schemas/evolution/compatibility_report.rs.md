<!-- Schemas / compatibility report; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility report contract for Reference Data `schemas/evolution`. The planned target `src/schemas/evolution/compatibility_report.rs` appears in the [pinned master](../../../REFERENCE-DATA-DESIGN.md) at source line 637.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated by this companion.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. For compatibility report, link the schemas / evolution record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. This boundary returns scoped reference data or administrative evidence only; aliases do not replace owner identities or change meanings, and a staged edition is not active.

# Integration

~~~text
authorized semantic owner and candidate data-package metadata
   ↓
Schemas / compatibility report
   ↓
typed dataset registry
~~~

# Scalability

No semantic limit is imposed on eligible compatibility report work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For compatibility report, link the schemas / evolution record to its original source edition, scope and cutoff. The latter must retain prior qualified state and cannot grant authority.
