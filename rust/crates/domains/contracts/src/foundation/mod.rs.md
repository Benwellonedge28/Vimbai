<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `administration_reference.rs`, `common_reexports.rs`, `errors.rs`, `instance.rs`, `invariants.rs`, `operation.rs`, `outcomes.rs`, `revision_control.rs`, `validation.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 554.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Expose the Contracts domain’s versioned command and query ports; keep adapters private. Atomically bind result identity to authoritative transition. Keep the previously verified interfaces `administration_reference.rs`, `common_reexports.rs`, `errors.rs`, `instance.rs`, `invariants.rs`, `operation.rs`, `outcomes.rs`, `revision_control.rs`, `validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
verified command envelope
   ↓
Src Foundation composition boundary
   ↓
Contracts application/repository
~~~

# Scalability

No semantic limit is imposed on eligible contract work or evidence. Page scoped reads or segment work under explicit deployment budgets; preserve admitted state and return typed continuation.

# Determinism

Pin effective time, rule and content editions before evaluating authority or outcomes. Order equal timestamps by authoritative sequence and stable ID; replay uses the original input identity.

# Resource safety

Use safe Rust, release admission leases on cancellation, and keep restricted source bytes with their owners. Do not hold a store transaction across a network call or disclose private context through errors.

# Errors

Distinguish RevisionConflict / OutcomeUnknown. If a business outcome is uncertain, retain original operation identity and use receipt recovery instead of sending a new intent.

# Serialization

Use a versioned typed representation with `book_id, contract_id, operation_id, expected_revision, outcome_ref`. Keep missing, withheld, explicit zero and unsupported state distinct. Unknown state-changing versions cannot mutate authoritative data.

# Testing

**Proposed; NotRun.** NotRun. Register scoped X with one source reference, then lose the reply after commit. Retry same operation returns the original registration; changed intent under same ID conflicts; same title in a separate Book is not a duplicate. Exercise the composition with the verified neighboring interfaces `administration_reference.rs`, `common_reexports.rs`, `errors.rs`, `instance.rs`, `invariants.rs`, `operation.rs`, `outcomes.rs`, `revision_control.rs`, `validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
