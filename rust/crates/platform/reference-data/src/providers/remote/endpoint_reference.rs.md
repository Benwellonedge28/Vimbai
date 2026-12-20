<!-- Endpoint Reference evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the endpoint reference contract for Reference Data `providers/remote`. The pinned owner design declares `src/providers/remote/endpoint_reference.rs` at line 755.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage.

# Invariants

Preserve raw values/units and explicit mapping status. Mapped syntax is not verified authority; collisions and missing required provenance block qualification. For endpoint reference, link the providers / remote record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition.

# Integration

~~~text
approved source and original versioned package
   ↓
Endpoint Reference evidence shape
   ↓
staged normalized candidates and review
~~~

# Scalability

No semantic limit is imposed on eligible endpoint reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MappingAmbiguous`, `InputMalformed`, `ProvenanceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_id`, `source_record_id`, `evidence_ref`, `mapping_edition`, `quality_state`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two source codes with equal names refer to different jurisdictions. Keep stable distinct IDs and flag ambiguous lookup instead of conflating them. Independently at this leaf, exercise the declared output fields: Keep the qualified source_id for edition A. When edition B is staged but has no independent source result, return B as unqualified in quality_state; matching displayed values do not move the old evidence to B. Observe no owner write.
