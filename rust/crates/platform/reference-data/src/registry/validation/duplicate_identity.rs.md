<!-- Registry / duplicate identity; planned design only, no implementation claimed. -->

# Ownership

This file owns the duplicate identity contract for Reference Data `registry/validation`. The planned target `src/registry/validation/duplicate_identity.rs` appears in the [pinned master](../../../REFERENCE-DATA-DESIGN.md) at source line 681.

# Does not own

This file does not own Common numerical or calendar semantics, statutory legal interpretations, accounting standards decisions, market observations, Book permissions or cache storage. No protected action is initiated here.

# Invariants

Dataset references never replace the owner's semantics. Scope identity independently from display aliases; unknown/unsupported code remains explicit. For duplicate identity, link the registry / validation record to its original source edition, scope and cutoff. Incomplete evidence may not become a qualified read or published edition. Staged data is not active evidence. Aliases do not replace owner identity or authoritative semantics.

# Integration

~~~text
authorized semantic owner and candidate data-package metadata
   ↓
Registry / duplicate identity
   ↓
typed dataset registry
~~~

# Scalability

No semantic limit is imposed on eligible duplicate identity work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnknownCode`, `OwnerMismatch`, `SchemaUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `dataset_id`, `semantic_owner`, `schema_edition`, `record_id`, `effective_interval`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For duplicate identity, link the registry / validation record to its original source edition, scope and cutoff. Keep the count and labels equal but swap one owning identity or version; the candidate fails cutover and the original remains readable.
