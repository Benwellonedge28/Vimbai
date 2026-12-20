<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `counterparty_reference.rs`, `effective_time.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `liability_record.rs`, `liability_scope.rs`, `liability_state.rs`, `measurement_basis.rs`, `obligation_reference.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 257.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Expose the declared sibling contracts (`counterparty_reference`, `effective_time`, `errors`, `identifiers`, `invariants`, `liability_record`, `liability_scope`, `liability_state`, `measurement_basis`, `obligation_reference`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Keep the previously verified interfaces `counterparty_reference.rs`, `effective_time.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `liability_record.rs`, `liability_scope.rs`, `liability_state.rs`, `measurement_basis.rs`, `obligation_reference.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Scoped contract and counterparty evidence
   ↓
Src Foundation composition boundary
   ↓
Liability aggregate
~~~

# Scalability

No semantic limit is imposed on valid foundation records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by scope, obligation effective instant and scoped revision. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Admit writes using expected version and owner authorization; release locks before evidence-provider I/O.

# Errors

Use typed outcomes for InvalidScope / StaleRevision / MissingAuthority / UnsupportedBasis. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `liability_id`, `obligation_ref`, `book_ref`, `effective_at`, `revision`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Identity, recognition and classification (NotRun). Register contract C revision 2 with verified obligations L1 USD100 and L2 USD50 in the same Book. Replay the identical operation and retain exactly two IDs. Retarget L1's confirmation to another Book or omit qualifying Accounting evidence: retain the prior state without classifying the record as recognized. A report issued at revision 2 remains reproducible after a revision 3 reclassification. Exercise the composition with the verified neighboring interfaces `counterparty_reference.rs`, `effective_time.rs`, `errors.rs`, `identifiers.rs`, `invariants.rs`, `liability_record.rs`, `liability_scope.rs`, `liability_state.rs`, `measurement_basis.rs`, `obligation_reference.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
