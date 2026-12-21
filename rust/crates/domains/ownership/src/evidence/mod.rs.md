<!-- Src Evidence module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named evidence module interfaces, including `approval_evidence.rs`, `beneficial_owner_evidence.rs`, `contract_evidence.rs`, `document_reference.rs`, `ownership_evidence.rs`, `provenance.rs`, `succession_evidence.rs`, `title_evidence.rs`, `transfer_evidence.rs`. The pinned owner design declares `src/evidence/mod.rs` at line 778.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `approval_evidence`, `beneficial_owner_evidence`, `contract_evidence`, `document_reference`, `ownership_evidence`, `provenance`, `succession_evidence`, `title_evidence`, `transfer_evidence`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Expose each previously verified child interface only in its declared role: `approval_evidence.rs`, `beneficial_owner_evidence.rs`, `contract_evidence.rs`, `document_reference.rs`, `ownership_evidence.rs`, `provenance.rs`, `succession_evidence.rs`, `title_evidence.rs`, `transfer_evidence.rs`. Importing the group dispatches no work.

# Integration

~~~text
Independent origin and verifier records
   ↓
Src Evidence module boundary
   ↓
Ownership evidence index
~~~

# Scalability

No semantic limit is imposed on eligible evidence records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by causal prerequisites then original owner sequence and operation ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Bound queues and preserve durable checkpoints. Never hold a write lock through owner I/O or fall back to a new ID.

# Errors

Use typed OwnerUnavailable / AuthorityExpired / ChangedIntent / OutcomeUnknown outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `evidence_ref`, `owner_ref`, `object_ref`, `edition`, `qualified_state`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Temporal and offline replay (NotRun). On device D, record a proposed transfer of eight units on scoped edition 9. Authority is revoked before reconnect; retain draft but do not move title. Separately, inject a lost reply after an authorized transfer commits; same original ID and intent resolves once, altered units conflict. A backdated correction produces a distinct restated view without changing the prior recorded cutoff. In a synthetic composition fixture, import each previously qualified child (`approval_evidence.rs`, `beneficial_owner_evidence.rs`, `contract_evidence.rs`, `document_reference.rs`, `ownership_evidence.rs`, `provenance.rs`, `succession_evidence.rs`, `title_evidence.rs`, `transfer_evidence.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
