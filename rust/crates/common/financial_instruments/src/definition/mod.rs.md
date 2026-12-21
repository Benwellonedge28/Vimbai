<!-- Src Definition interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `effective_period.rs`, `metadata.rs`, `version.rs`. The pinned owner design declares `src/definition/mod.rs` at line 344.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `attributes`, `completeness`, `effective_period`, `extensions`, `instrument`, `instrument_family`, `instrument_template`, `instrument_type`, `metadata`, `version`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent. Verify the declared composition of these previously qualified child contracts: `effective_period.rs`, `metadata.rs`, `version.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Approved issuer and instrument evidence
   ↓
Src Definition interface composition
   ↓
Instrument definition schema
~~~

# Scalability

No semantic limit is imposed on valid definition records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `instrument_id`, `type_ref`, `term_rev`, `valid_interval`, `source`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Issuer, class and independent venue identity (NotRun). Two authorized issuers use the same class label, and a venue reuses ticker X in a later effective interval. Keep exact issue/issuer/class/venue and historical cutoff distinct. Preserve existing Equity class behavior, including its limited vocabulary and Book-scoped classes without company field; any new qualified issuer mapping must reject ambiguity rather than guess. For this module, compare closure over `effective_period.rs`, `metadata.rs`, `version.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
