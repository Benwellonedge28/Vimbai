<!-- Src Subjects interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `custodian_reference.rs`, `estate_reference.rs`, `foundation_reference.rs`, `government_reference.rs`, `household_reference.rs`, `nominee_reference.rs`, `organisation_reference.rs`, `person_reference.rs`, `subject_validation.rs`, `trust_reference.rs`. The pinned owner design declares `src/subjects/mod.rs` at line 250.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared local contracts without new administrative or financial effects: `custodian_reference`, `estate_reference`, `foundation_reference`, `government_reference`, `household_reference`, `nominee_reference`, `organisation_reference`, `person_reference`, `subject_validation`, `trust_reference`. Admission and mutation remain with their individual contracts. Every accepted decision must match tenant, applicable Book, exact object and owner scope. Economic, legal, beneficial, governance and custodial measures must not be substituted for one another. Verify the declared composition of these previously qualified child contracts: `custodian_reference.rs`, `estate_reference.rs`, `foundation_reference.rs`, `government_reference.rs`, `household_reference.rs`, `nominee_reference.rs`, `organisation_reference.rs`, `person_reference.rs`, `subject_validation.rs`, `trust_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Identity and authoritative registry sources
   ↓
Src Subjects interface composition
   ↓
Ownership subject references
~~~

# Scalability

No semantic limit is imposed on eligible subjects records. Use bounded policy-driven processing, chunked continuation or explicit unavailable coverage rather than silent truncation.

# Determinism

Pin declared inputs, scope and time. Order by object identity, qualified class, effective start and scoped ID. A live label, hash map iteration or message arrival cannot determine economic results.

# Resource safety

Use safe Rust. Reserve effect under expected revision, release locks before remote checks, and require canonical exact arithmetic.

# Errors

Use typed InvalidScope / StaleRevision / MissingAuthority / InvalidQuantity outcomes. Preserve qualified prior state when a request is denied or unconfirmed; unknown is not lack of an obligation, legacy value or zero.

# Serialization

Version boundary fields `subject_ref`, `subject_kind`, `source_edition`, `capacity`, `scope`. Store stable IDs, exact quantities or reduced rational fractions with explicit basis; currency and unit never inferred from display. Preserve absent, null and unsupported distinctly.

# Testing

**Proposed; NotRun.** Identity and ownership scope (NotRun). Two unrelated issuers use the same class label and two holders use the same name. Register 100 units in each exact issuer/class with stable IDs. An approval from the other issuer or a Book user role cannot commit a transfer. A same-owner profile change preserves historical IDs and grants no access; test across Personal, Household, Community, Hustle, Sole Trader and Company. For this module, compare closure over `custodian_reference.rs`, `estate_reference.rs`, `foundation_reference.rs`, `government_reference.rs`, `household_reference.rs`, `nominee_reference.rs`, `organisation_reference.rs`, `person_reference.rs`, `subject_validation.rs`, `trust_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
