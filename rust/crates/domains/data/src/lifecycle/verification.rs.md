<!-- Data verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the verification contract for Data `lifecycle`. The planned target `src/lifecycle/verification.rs` appears in the pinned master at source line 518.

# Does not own

This file does not own domain source mutations, Accounting outcomes, access rights, legal determinations or writer activation; no external publication or dispatch, physical control, protected operation, or financial effect.

# Invariants

Define dataset scope and stable IDs. Catalogue presence, schema validity and authorized content availability are separate. No dataset lifecycle record can change another owner's source facts. For verification, carry lifecycle data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
verified data owner records and versioned catalogue metadata
   ↓
Data verification contract
   ↓
dataset lifecycle review and qualified reads
~~~

# Scalability

No semantic limit is imposed on eligible verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaConflict`, `SourceUnqualified`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `schema_edition`, `scope_ref`, `source_revision`, `lineage_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two scopes use same dataset label; migration preserves independent stable IDs and rejects accidental cross-link. Verify the verification result tracks its own scoped evidence; an unavailable owner result stays unresolved.
