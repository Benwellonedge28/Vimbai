## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What is built of this part is in `events/event_family.rs`; the rest waits for a user that needs it.

<!-- Src Events Obligations interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `obligation_assigned.rs`, `obligation_created.rs`, `obligation_defaulted.rs`, `obligation_expired.rs`, `obligation_fulfilled.rs`, `obligation_modified.rs`. The pinned owner design declares `src/events/obligations/mod.rs` at line 594.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `obligation_assigned`, `obligation_created`, `obligation_defaulted`, `obligation_expired`, `obligation_fulfilled`, `obligation_modified`, `obligation_released`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `obligation_assigned.rs`, `obligation_created.rs`, `obligation_defaulted.rs`, `obligation_expired.rs`, `obligation_fulfilled.rs`, `obligation_modified.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Authorized contract and liability events
   ↓
Src Events Obligations interface composition
   ↓
Obligation descriptors
~~~

# Scalability

No semantic limit is imposed on valid events/obligations records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by qualified event source, component and original owner revision. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Minimize source retention and validate bounded inputs. These contracts observe business records only and cannot perform underlying operations.

# Errors

Use typed EvidenceMissing / WrongEvidenceKind / ScopeMismatch / IncompleteCoverage outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_id`, `obligation_ref`, `period`, `affected_amount`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Separately verified observations across domains (NotRun). Within one authorized Book, observe 12 ordered, 10 dispatched, nine accepted and one awaiting disposition. Amount proposed at USD2.50 per accepted unit is USD22.50 under approved terms, not evidence of issued payable, verified payment or journal. Source and destination facts are distinct. Administrative environmental/biological/production records use opaque eligible owner references only; no methods or operational controls. For this module, compare closure over `obligation_assigned.rs`, `obligation_created.rs`, `obligation_defaulted.rs`, `obligation_expired.rs`, `obligation_fulfilled.rs`, `obligation_modified.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
