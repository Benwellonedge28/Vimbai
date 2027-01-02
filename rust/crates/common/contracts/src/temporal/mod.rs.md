## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Src Temporal composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src temporal module surface and declared child composition, including `commencement_date.rs`, `contract_dates.rs`, `cure_period.rs`, `effective_date.rs`, `execution_date.rs`, `expiration_date.rs`, `formation_date.rs`, `maturity_date.rs`, `notice_period.rs`, `performance_interval.rs`, `renewal_period.rs`, `schedule_reference.rs`, `survival_period.rs`, `temporal_validation.rs`. The pinned owner design declares `src/temporal/mod.rs` at line 784.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `commencement_date`, `contract_dates`, `cure_period`, `effective_date`, `execution_date`, `expiration_date`, `formation_date`, `maturity_date`, `notice_period`, `performance_interval`, `renewal_period`, `schedule_reference`, `survival_period`, `temporal_validation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal. Keep the previously verified interfaces `commencement_date.rs`, `contract_dates.rs`, `cure_period.rs`, `effective_date.rs`, `execution_date.rs`, `expiration_date.rs`, `formation_date.rs`, `maturity_date.rs`, `notice_period.rs`, `performance_interval.rs`, `renewal_period.rs`, `schedule_reference.rs`, `survival_period.rs`, `temporal_validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Calendar and qualified contract dates
   ↓
Src Temporal composition boundary
   ↓
Contract temporal semantics
~~~

# Scalability

No semantic limit is imposed on valid temporal records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `date_field`, `instant`, `calendar_ref`, `edition`, `qualification`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Contract identity, version and parties (NotRun). Two companies reuse document number C-1 and display the same venue/class labels. Qualified contract identity includes exact approved owner scope and revision, so no merge. Changing a Book profile preserves original term identities and grants no action rights. A clause link to the wrong annex edition does not qualify despite identical text. Exercise the composition with the verified neighboring interfaces `commencement_date.rs`, `contract_dates.rs`, `cure_period.rs`, `effective_date.rs`, `execution_date.rs`, `expiration_date.rs`, `formation_date.rs`, `maturity_date.rs`, `notice_period.rs`, `performance_interval.rs`, `renewal_period.rs`, `schedule_reference.rs`, `survival_period.rs`, `temporal_validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
