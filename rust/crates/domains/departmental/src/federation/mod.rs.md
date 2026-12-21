<!-- Src Federation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `external_authority.rs`, `external_delivery_evidence.rs`, `external_department_reference.rs`, `external_service_request.rs`, `organisation_reference.rs`, `participant_reference.rs`, `reconciliation.rs`, `selective_disclosure.rs`, `shared_resource_reference.rs`, `shared_service_agreement_reference.rs`, `trust_evidence.rs`. The pinned owner design declares `src/federation/mod.rs` at line 3116.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Expose the declared sibling contracts (`external_authority`, `external_delivery_evidence`, `external_department_reference`, `external_service_request`, `organisation_reference`, `participant_reference`, `reconciliation`, `selective_disclosure`, `shared_resource_reference`, `shared_service_agreement_reference`, `trust_evidence`) under one family boundary. Loading this module changes no business state; effects belong to the individual command contracts. Scope every reference to its record owner and the applicable organization, Book and tenant. Historical editions and legacy responses remain reproducible; contemporary qualified results require applicable evidence. Verify the declared composition of these previously qualified child contracts: `external_authority.rs`, `external_delivery_evidence.rs`, `external_department_reference.rs`, `external_service_request.rs`, `organisation_reference.rs`, `participant_reference.rs`, `reconciliation.rs`, `selective_disclosure.rs`, `shared_resource_reference.rs`, `shared_service_agreement_reference.rs`, `trust_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Independent organizations and their authorities
   ↓
Src Federation interface composition
   ↓
Federated Departmental coordinator
~~~

# Scalability

No semantic limit is imposed on valid federation records. Apply caller/owner resource policy with explicit continuation, unavailable capacity or incomplete coverage; do not report a truncated result as definitive.

# Determinism

Pin source revisions and effective time, and order by causal prerequisites followed by stable owner operation ID. Ignore incidental wall-clock arrival order. Do not reinterpret past decisions after a correction.

# Resource safety

Use safe Rust. Persist outbox and eligible local transition together; release locks before remote queries and use bounded resumable queues.

# Errors

Use typed outcomes for DependencyMissing / RevisionConflict / AuthorityRevoked / OutcomeUnknown. Do not map unknown, unauthorized or missing evidence to a successful no-op. Preserve durable evidence of an attempted transition.

# Serialization

Version the boundary fields `local_scope`, `remote_scope`, `participant_ref`, `authority_ref`, `agreement_revision`. Preserve stable scoped IDs, explicit unit and exact amounts where present; keep absent, null, redacted, unknown and zero distinct where the declared source schema supports them.

# Testing

**Proposed; NotRun.** Lost replies and offline replay (NotRun). Device D records operation U on revision 7 while offline; owner advances to revision 8 and rejects applying old authority. Preserve provisional draft. A separate authorized operation writes once but loses its reply: resolving original U2 returns one committed effect, while a changed intent with same ID returns conflict. No retry to a downstream owner while outcome is unknown. For this module, compare closure over `external_authority.rs`, `external_delivery_evidence.rs`, `external_department_reference.rs`, `external_service_request.rs`, `organisation_reference.rs`, `participant_reference.rs`, `reconciliation.rs`, `selective_disclosure.rs`, `shared_resource_reference.rs`, `shared_service_agreement_reference.rs`, `trust_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
