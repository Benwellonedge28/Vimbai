<!-- Src Classification module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classification module interfaces, including `classification_mapping.rs`, `contractual_characteristics.rs`, `custom_classification.rs`, `instrument_category.rs`, `instrument_group.rs`, `listing_status.rs`, `maturity_class.rs`, `negotiability.rs`, `security_status.rs`, `seniority.rs`, `taxonomy.rs`, `transferability.rs`, `underlying_class.rs`. The pinned owner design declares `src/classification/mod.rs` at line 389.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `classification_mapping`, `contractual_characteristics`, `custom_classification`, `instrument_category`, `instrument_group`, `listing_status`, `maturity_class`, `negotiability`, `security_status`, `seniority`, `taxonomy`, `transferability`, `underlying_class`. Resolve individual prerequisite evidence before qualified interpretation. Preserve exact definition scope and source edition. Quoted price, terms, actual position, contractual payment, confirmed settlement and Ledger posting remain independent. Expose each previously verified child interface only in its declared role: `classification_mapping.rs`, `contractual_characteristics.rs`, `custom_classification.rs`, `instrument_category.rs`, `instrument_group.rs`, `listing_status.rs`, `maturity_class.rs`, `negotiability.rs`, `security_status.rs`, `seniority.rs`, `taxonomy.rs`, `transferability.rs`, `underlying_class.rs`. Importing the group dispatches no work.

# Integration

~~~text
Qualified registry terms and taxonomy
   ↓
Src Classification module boundary
   ↓
Instrument classification inputs
~~~

# Scalability

No semantic limit is imposed on valid classification records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin terms/schema edition, scope and temporal basis. Order by qualified issuer namespace, effective edition and stable issue/class ID. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Validate bounded exact metadata and scope before entering a registry; do not guess maps or duplicate source records.

# Errors

Use typed IdentityCollision / UnknownNamespace / IssuerMismatch / UnsupportedType outcomes. Keep existing qualified definition and evidence unchanged when admission fails.

# Serialization

Version boundary fields `classification_ref`, `instrument_id`, `edition`, `basis`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Issuer, class and independent venue identity (NotRun). Two authorized issuers use the same class label, and a venue reuses ticker X in a later effective interval. Keep exact issue/issuer/class/venue and historical cutoff distinct. Preserve existing Equity class behavior, including its limited vocabulary and Book-scoped classes without company field; any new qualified issuer mapping must reject ambiguity rather than guess. In a synthetic composition fixture, import each previously qualified child (`classification_mapping.rs`, `contractual_characteristics.rs`, `custom_classification.rs`, `instrument_category.rs`, `instrument_group.rs`, `listing_status.rs`, `maturity_class.rs`, `negotiability.rs`, `security_status.rs`, `seniority.rs`, `taxonomy.rs`, `transferability.rs`, `underlying_class.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
