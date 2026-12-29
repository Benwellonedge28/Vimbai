## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Src Foundation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src foundation module surface and declared child composition, including `contract_definition.rs`, `contract_reference.rs`, `contract_schema.rs`. The pinned owner design declares `src/foundation/mod.rs` at line 417.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `contract`, `contract_capabilities`, `contract_constraints`, `contract_context`, `contract_definition`, `contract_descriptor`, `contract_envelope`, `contract_reference`, `contract_schema`. Resolve individual prerequisite evidence before qualified interpretation. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal. Keep the previously verified interfaces `contract_definition.rs`, `contract_reference.rs`, `contract_schema.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
Qualified contract definitions
   ↓
Src Foundation composition boundary
   ↓
Common structural semantics
~~~

# Scalability

No semantic limit is imposed on valid foundation records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `contract_ref`, `definition_ref`, `schema_rev`, `scope`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Contract identity, version and parties (NotRun). Two companies reuse document number C-1 and display the same venue/class labels. Qualified contract identity includes exact approved owner scope and revision, so no merge. Changing a Book profile preserves original term identities and grants no action rights. A clause link to the wrong annex edition does not qualify despite identical text. Exercise the composition with the verified neighboring interfaces `contract_definition.rs`, `contract_reference.rs`, `contract_schema.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
