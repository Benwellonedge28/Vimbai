# B278 Jurisdiction original recovery 04
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 0d6c56d878649ac717061b1866a3c49567cf1ccf; rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md characters 45001–60000 of 103860. Semantic digest.
Data remainder: extraterritorial, functional_jurisdictions, regimes, relationships, treaties, recognition_claims, boundaries, historical, localisation, standards/{iso_3166/{countries,subdivisions,formerly_used},un_m49,un_locode,national,mappings}, schemas, snapshots, manifests, licenses. Countries and authorities are records, not per-country Rust files.
Docs: architecture, contracts, decisions, jurisdiction_model, authority_model, territorial_model, legal_systems, scope_resolution, disputed_jurisdictions, temporal_model, standards, data_governance, security, migration, verification, file_specifications.
Tests: identity, classification, countries, territories, administrative, authorities, legal_systems, supranational, special_jurisdictions, customary, maritime, aviation, extraterritorial, functional, relationships, scope, context, resolution, recognition, treaties, standards, temporal, historical, lifecycle, localisation, registry, custom, provenance, integrity, updates, recovery, compatibility, interoperability, completeness, concurrency, property, fuzz, offline, scale, integration, fixtures.
Benches: jurisdiction_lookup.rs, authority_lookup.rs, relationship_traversal.rs, historical_resolution.rs, scope_matching.rs, registry_loading.rs, concurrent_readers.rs.
IDs: JurisdictionId, JurisdictionDefinitionId, CountryId, TerritoryId, AdministrativeDivisionId, AuthorityId, LegalSystemId, RegimeId, TreatyReferenceId, JurisdictionRelationshipId, RegistrySnapshotId. External codes may change or be reassigned.
Original proposed contracts:
```rust
pub struct JurisdictionDefinition {
 pub jurisdiction_id: JurisdictionId,
 pub definition_id: JurisdictionDefinitionId,
 pub names: JurisdictionNames,
 pub classifications: Vec<ClassificationReference>,
 pub territories: Vec<TerritoryReference>,
 pub authorities: Vec<AuthorityReference>,
 pub legal_systems: Vec<LegalSystemReference>,
 pub scopes: Vec<JurisdictionScope>,
 pub relationships: Vec<JurisdictionRelationship>,
 pub external_identifiers: Vec<ExternalIdentifier>,
 pub recognition_claims: Vec<RecognitionClaimReference>,
 pub effective_period: EffectivePeriod,
 pub status: JurisdictionStatus,
 pub provenance: DefinitionProvenance,
 pub extensions: JurisdictionExtensions,
}
pub struct TaxJurisdictionReference {
 pub jurisdiction: JurisdictionId,
 pub authority: Option<AuthorityId>,
 pub regime: Option<RegimeId>,
 pub definition: JurisdictionDefinitionId,
}
```
Namespaces: international, national, subnational, regional, supranational, historical, customary, functional, organisation, private, custom. Private registration cannot confer public authority.
Standards: ISO 3166-1/-2/-3, UN M49, UN/LOCODE, ISO 17442, ISO 8601, BCP 47, IANA TZDB, national administrative standards and authority registries. No duplicate LEI, timezone, language or GIS engines.
Relationships: contains, administers, delegates to, member of, overlaps, recognises, claims, succeeds, precedes, associated with, applies within, excludes. Hierarchical cycles prohibited; other relationships may be reciprocal or cyclic.
Legal systems: common, civil, customary, religious, mixed, statutory, treaty-based. No legal reasoning engine. Authorities: central banks, revenue, customs, securities, insurance, pensions, competition, privacy, environmental, labour, corporate registrars, standards, courts, tribunals, municipal. Preserve mandate, scope, legal basis, dates, succession, provenance.
Tax and customs references only: no rates, liabilities, residency determination, clearance or duty calculation. Unknown jurisdiction never implies default tax rate. Currency owns monetary identity and legal-tender relationships, including multiple currencies, shared currency, foreign issuance, unions, historical changes, commercial acceptance distinct from legal tender. Incorporation does not determine accounting currency. Instrument example: issuer, governing law, listing, custodian, investor residence, settlement may all differ. Context partial: citizenship, residence, domicile, tax residency, incorporation, establishment, operations, asset, transaction, service, delivery, governing law, venue; table continues.
Proposed reconciliation: validated construction and immutable revisions; generic scoped references rather than consumer-specific types; shared identifiers, temporal, classification, provenance and standards contracts; explicit resource budgets; namespaced versioned extensions; one authoritative relationship record; pinned historical resolution. Independent tests use generic fixtures. Consumer migration external. No new dependency edges or changes to canonical contracts, Accounting, Ledger Core or Rust. No tests executed. Final signatures, physical ownership, normative precedence and approval pending. Next offset 60001.
