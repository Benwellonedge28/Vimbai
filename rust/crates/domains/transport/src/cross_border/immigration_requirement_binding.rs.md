<!-- Transport immigration requirement binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns immigration requirement binding for Transport `cross_border`. Planned Rust target: `src/cross_border/immigration_requirement_binding.rs`. This is a design contract, not an existing callable interface.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Store qualified administrative reference and applicability; no document fabrication or advice on avoiding controls.

# Integration

~~~text
external authorities and qualified administrative evidence
   ↓
Transport immigration requirement binding contract
   ↓
scoped civilian journey and handoff readers
~~~

# Scalability

No semantic limit is imposed on valid Transport records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by leg occurrence, authority namespace and effective edition. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for leg, authority/document reference, validity, scope and disposition. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

**Proposed; NotRun.** **Independent administrative evidence.** Given a qualified reported border crossing but no permit or receiving authority acceptance for the cargo line, record crossing only. An unrelated authority document and an expired receipt cannot qualify that line. Verify the immigration requirement binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
