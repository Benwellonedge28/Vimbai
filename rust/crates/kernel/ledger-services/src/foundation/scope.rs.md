<!-- Scope owner evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the Ledger Services `foundation/scope` contract for downstream Ledger Services capability. The pinned owner design declares `src/foundation/scope.rs` at line 200.

# Does not own

This file does not own accounting policy, authority issuance, restore activation, consensus, cryptographic primitive implementation, or canonical ledger effects. Read those from their owning services; this module composes them for its declared result.

# Invariants

Bind tenant, Book and allowed selection independently, with no cross-scope inference from equal IDs. Never use a presentation alias, trace ID or scalar as proof of authority, completeness or posting.

# Integration

~~~text
owner-issued identifiers, scope and typed primitives
   ↓
Scope owner evidence
   ↓
downstream Ledger Services capability
~~~

# Scalability

No semantic limit is imposed on eligible scoped foundation work. Propagate ownership and cancellation without dropping required evidence or substituting values. Actual limits and partial coverage must be explicit.

# Determinism

Replay at the same snapshot, input editions and policy using stable typed keys and fixed ordering. A resource budget may change the terminal coverage, but never the values or provenance of already qualified rows.

# Resource safety

Propagate ownership and cancellation without dropping required evidence or substituting values. Implement with Safe Rust; propagate cancellation and release owned permits, cursors and leases on every exit. Do not hold an owner write lock while awaiting external reads.

# Errors

Expose distinguishable outcomes for InvalidReference, UnknownVersion, IncompatibleCut. Map them at the boundary with safe details and include a retry or restart indication only where the scoped original identity remains valid.

# Serialization

Carry the schema version, scoped IDs and actual grade with TypedIdentity, Edition, ExactValue, OwnerEvidence, ActualGrade. Exact numeric values use Common encodings and currency/basis; distinguish zero, absent, withheld and unknown. Unknown versions cannot qualify automatically.

# Testing

**Proposed; NotRun.** Given: Two independent operations share one trace label and one owner returns the same display reference in two namespaces. Expected: Do not conflate attempts, effects, scopes, or completeness. Unsupported versions remain unqualified. At this module, retain separate scoped records from before and after an unavailable required observation; preserve the previously qualified value and make local coverage visibly incomplete.

## As built, 2027-01-01

Built in `scope.rs`. Tested by `the_same_book_id_in_two_tenants_is_two_scopes`. The ledger kernel's own types are reused rather than made again.
