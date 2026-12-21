# Ownership

This file owns mod for Purchases `capture`. Planned Rust target: `src/capture/mod.rs`. This is a design contract, not an existing callable interface.

Exact repository placement verified against pinned master line 1140; planned design only, not implementation evidence.

# Does not own

This file does not own Book or tenancy membership, legal qualification, funds custody, accounting recognition, ledger posting, or the mutable records maintained by an external owner.

# Invariants

Expose qualified source intake, review and promotion interfaces; extraction outputs are provisional and unsupported source fails closed. Treat requested, planned, owner-accepted and evidenced actual outcomes as distinct. Every match and write stays within authorized tenant, Book and operator scope.

Reconciliation rule: Expose only the pinned direct administrative child contracts manual_capture.rs, receipt_capture.rs, invoice_capture.rs, multimodal_reference.rs, extracted_fields.rs, extraction_confidence.rs, candidate_purchase.rs, duplicate_candidate.rs, review_requirements.rs, user_confirmation.rs, correction_evidence.rs, validation.rs; imported module registration is inert, not execution or owner receipt.

# Integration

```text
authorized uploads and reviewed source extraction
   ↓
mod
   ↓
Purchases draft and reviewer
```

# Scalability

No semantic limit is imposed on valid Purchases records. Page or stream at a pinned snapshot within caller policy budgets; incomplete results carry continuation or explicit coverage.

# Determinism

Pin input revisions and effective instants; order by scope, source and acceptance revision. Do not use runtime wall-clock order as a business revision. Preserve historical editions after correction.

# Resource safety

Use safe Rust and checked arithmetic. Bound temporary buffers and locks; never hold a write lock through external work. Cancel at durable boundaries, and reconcile already-dispatched requests by original scoped ID.

# Errors

Distinguish InvalidInput, ScopeDenied, StaleRevision, Conflict, Unsupported and OutcomeUnknown. Surface qualified rejections separately from absent evidence or disconnected providers; report no confirmed effect until its owner receipt is known.

# Serialization

Use versioned serialization for source ID, extraction, authority revision and provisional state. Carry exact quantities and explicit units, UTC instants with origin timezone where relevant, and stable IDs without lossy normalization. Preserve unknown separately from zero and absent.

# Testing

File-specific proposed acceptance (NotRun): For purchases capture load exactly 12 registered child descriptors from the approved catalogue; withhold validation.rs and observe incomplete closure, no owner write or confirmed operation.

See [P130-A](../../PURCHASES-ACQUISITION-AND-MATCHING-ACCEPTANCE-130.md#p130-a) (NotRun). Build the acceptance fixture at this module boundary and isolate its invariant with one positive and one violating assertion. A rejected attempt must leave state and owner receipts unchanged.
