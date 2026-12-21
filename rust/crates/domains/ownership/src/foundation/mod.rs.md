<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `errors.rs`, `identifiers.rs`, `invariants.rs`, `ownership_capacity.rs`, `ownership_fraction.rs`, `ownership_interest.rs`, `ownership_object.rs`, `ownership_quantity.rs`, `ownership_scope.rs`, `ownership_state.rs`, `ownership_subject.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 222.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `errors`, `identifiers`, `invariants`, `ownership_capacity`, `ownership_fraction`, `ownership_interest`, `ownership_object`, `ownership_quantity`, `ownership_scope`, `ownership_state`, `ownership_subject`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Keep the previously verified interfaces `errors.rs`, `identifiers.rs`, `invariants.rs`, `ownership_capacity.rs`, `ownership_fraction.rs`, `ownership_interest.rs`, `ownership_object.rs`, `ownership_quantity.rs`, `ownership_scope.rs`, `ownership_state.rs`, `ownership_subject.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Authorized subject and object references
   ↓
Src Foundation composition boundary
   ↓
Ownership aggregates
~~~

# Scalability

No semantic limit is imposed on eligible foundation records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by object identity, qualified class, effective start and scoped ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Reserve effect under expected revision, release locks before remote checks, and require canonical exact arithmetic.

# Errors

Use typed InvalidScope / StaleRevision / MissingAuthority / InvalidQuantity outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `interest_id`, `subject_ref`, `object_ref`, `scope`, `edition`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Identity and ownership scope (NotRun). Two unrelated issuers use the same class label and two holders use the same name. Register 100 units in each exact issuer/class with stable IDs. An approval from the other issuer or a Book user role cannot commit a transfer. A same-owner profile change preserves historical IDs and grants no access; test across Personal, Household, Community, Hustle, Sole Trader and Company. Exercise the composition with the verified neighboring interfaces `errors.rs`, `identifiers.rs`, `invariants.rs`, `ownership_capacity.rs`, `ownership_fraction.rs`, `ownership_interest.rs`, `ownership_object.rs`, `ownership_quantity.rs`, `ownership_scope.rs`, `ownership_state.rs`, `ownership_subject.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
