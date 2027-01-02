## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, a sale recorded as events before it is posted, needs none of it.

<!-- Src Privacy interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `disclosure_projection.rs`, `minimum_event_data.rs`, `privacy_validation.rs`, `private_participant_reference.rs`, `sensitive_field_reference.rs`. The pinned owner design declares `src/privacy/mod.rs` at line 1026.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `disclosure_projection`, `minimum_event_data`, `privacy_validation`, `private_participant_reference`, `sensitive_field_reference`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `disclosure_projection.rs`, `minimum_event_data.rs`, `privacy_validation.rs`, `private_participant_reference.rs`, `sensitive_field_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized field and disclosure policies
   ↓
Src Privacy interface composition
   ↓
Scoped event views and exports
~~~

# Scalability

No semantic limit is imposed on valid privacy records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified source edition, evidence identity and permitted purpose. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Retain scoped opaque references and approved projections. Do not expose private values via diagnostics or lookup errors.

# Errors

Use typed DisclosureDenied / EvidenceUnavailable / IntegrityMismatch / OwnerMismatch outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `scope`, `fields`, `purpose`, `policy_rev`, `decision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Integrity, privacy and authority (NotRun). Prepare independently intact evidence for another Book with same amounts and original-looking ID. Qualified validation refuses scope despite matching bytes/metadata. A restricted beneficiary reference remains opaque in authorized minimum-data projection and absent where not authorized. Correcting a source preserves original independently authorized evidence and disclosure cutoffs. For this module, compare closure over `disclosure_projection.rs`, `minimum_event_data.rs`, `privacy_validation.rs`, `private_participant_reference.rs`, `sensitive_field_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
