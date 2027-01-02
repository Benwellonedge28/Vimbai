## As built, 2026-12-30

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Who took part.

<!-- Src Participants interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `anonymous_participant.rs`, `beneficiary_reference.rs`, `counterparty_reference.rs`, `economic_agent.rs`, `intermediary_reference.rs`, `participant_assignment.rs`, `participant_reference.rs`, `participant_role.rs`, `participant_validation.rs`, `reporting_entity_reference.rs`, `unknown_participant.rs`. The pinned owner design declares `src/participants/mod.rs` at line 442.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `anonymous_participant`, `beneficiary_reference`, `counterparty_reference`, `economic_agent`, `intermediary_reference`, `participant_assignment`, `participant_reference`, `participant_role`, `participant_validation`, `reporting_entity_reference`, `unknown_participant`. Resolve individual prerequisite evidence before qualified interpretation. Every effect must preserve authoritative scope and source edition. Observation, acceptance, financial recognition, settlement and durable posting are distinct. Verify the declared composition of these previously qualified child contracts: `anonymous_participant.rs`, `beneficiary_reference.rs`, `counterparty_reference.rs`, `economic_agent.rs`, `intermediary_reference.rs`, `participant_assignment.rs`, `participant_reference.rs`, `participant_role.rs`, `participant_validation.rs`, `reporting_entity_reference.rs`, `unknown_participant.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Identity and owner evidence
   ↓
Src Participants interface composition
   ↓
Typed economic participants
~~~

# Scalability

No semantic limit is imposed on valid participants records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin event/schema edition, scope and temporal basis. Order by scope, original event identity, effective and recorded edition. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate exact typed fields and scope before allocating or publishing; keep source references bounded.

# Errors

Use typed InvalidIdentity / ScopeMismatch / UnsupportedType / InvalidTime outcomes. Keep committed state and earlier qualified evidence unchanged when admission fails.

# Serialization

Version boundary fields `event_ref`, `party_ref`, `role`, `capacity`, `edition`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Scope, stable identity and exact temporal facts (NotRun). Two authorized producers use source ID 8 for separate occurrences in different Books; store distinct scoped fact IDs. A measured record may declare only a civil date, not an instant. Require independent occurrence, observation, recording and effective date metadata and never infer Calendar conversion. A Book profile change preserves prior namespaced facts and never grants permissions. For this module, compare closure over `anonymous_participant.rs`, `beneficiary_reference.rs`, `counterparty_reference.rs`, `economic_agent.rs`, `intermediary_reference.rs`, `participant_assignment.rs`, `participant_reference.rs`, `participant_role.rs`, `participant_validation.rs`, `reporting_entity_reference.rs`, `unknown_participant.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
