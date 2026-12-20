<!-- Document binding / document revision reference; planned design only, no implementation claimed. -->

# Ownership

This file owns the document revision reference contract for Gateway `document_binding`. The planned target `src/document_binding/document_revision_reference.rs` appears in the [pinned master](../../RUST-GATEWAY-DESIGN.md) at source line 2006.

# Does not own

This file does not own identity, membership and role grants, deployment, Wire types, accounting, ledger commits or arbitrary remote execution. No protected effect is executed here.

# Invariants

Bind only approved owned interfaces; do not arbitrate recognition, review, dispatch to arbitrary locations, or execute caller content. Delivery and domain effects remain distinct. For document revision reference, bind the document binding interface to an approved scope and edition. Neither configuration nor availability alone establishes authority or an applied effect. The record describes supported shape or a qualified result only. It cannot forward a request, change access, or infer a downstream write.

# Integration

~~~text
approved typed owner request and audience policy
   ↓
Document binding / document revision reference
   ↓
scoped recipient and qualified domain service
~~~

# Scalability

No semantic limit is imposed on eligible document revision reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnapproved`, `ProjectionDenied`, `EffectUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_ref`, `operation_id`, `projection_edition`, `audience_ref`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/document_binding/document_revision_reference.rs, use an isolated fixture for this contract: For document revision reference, bind the document binding interface to an approved scope and edition. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
