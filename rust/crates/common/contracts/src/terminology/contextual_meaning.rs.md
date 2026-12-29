## As built, 2026-12-29

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. Not built yet: the first user, the terms of a sale paid over several months, needs none of it.

<!-- Contextual meaning scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the contextual meaning contract in Common Contracts `terminology`. The pinned owner design declares `src/terminology/contextual_meaning.rs` at line 514.

# Does not own

This file does not own trade decisions, application mutations, treatment or causal claims, or downstream authoritative posting.

# Invariants

Resolve approved meaning only under matching term context. Preserve approved scope, exact term version and qualified evidence. A declared right or obligation does not prove acceptance, performance, payment or posted journal.

# Integration

~~~text
Approved definitions and locally scoped meaning
   ↓
Contextual meaning scoped evidence
   ↓
Contract term resolution
~~~

# Scalability

No semantic limit is imposed on valid terminology records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by owner namespace, exact revision and stable structure or party ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use bounded immutable references and keep scoped data out of logs.

# Errors

Use typed ScopeMismatch / IdCollision / UnsupportedSchema / MissingEvidence outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `term_ref`, `scope`, `revision`, `definition_kind`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** The term Base means net amount in agreement A and gross amount in agreement B. Keep both scoped meanings; a matching spelling alone cannot imply equivalent amounts.
