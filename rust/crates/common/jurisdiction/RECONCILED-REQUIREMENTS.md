> **Second half of the design, not a rival to it.** [JURISDICTION-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Jurisdiction — consolidated authoritative design candidate

Status: consolidation candidate, not frozen or implementation-certified. Existing FC register and approved governance take precedence; no new Cargo edge or file admission. Root Common package retained pending ADR-003/R1. Source confirmation: pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 0d6c56d878649ac717061b1866a3c49567cf1ccf, all 103860 characters inspected in B275–281. Existing archive is the primary baseline.

## Normative implementation architecture
Jurisdiction owns immutable reference definitions and scoped claims, not legal conclusions. All categories are data-driven. Use shared typed identities, versions, intervals, provenance, encoding, resource budgets and errors. No consumer registration, network, storage driver, authentication, GIS, tax, accounting or ledger engine. The original expansive directory inventory below is preserved as feature coverage, not a second physical module tree. Existing FC paths below are the only current candidates; additional behavior without a clear home requires explicit disposition before freeze.

## Candidate file contracts and algorithms
All leaf functions are pure over supplied immutable snapshots, with explicit budget and typed failure; no wall-clock reads or hidden mutable state. Names and signatures below are proposed, shared type binding remains open.

| FC | File | Contract and algorithm | Acceptance |
|---|---|---|---|
|193|applicability/context.rs|resolve(request, snapshot, budget): filter by explicit namespace, effective and knowledge intervals, scope predicates and evidence; return stable sorted candidates, reasons and missing evidence; never force a winner|overlap retained; missing context indeterminate|
|195|authority/instruments.rs|validate_instrument(reference, snapshot): bind issuer, revision, scope, source digest and validity; verify referenced endpoints; preserve revocation as new revision|repealed instrument historically addressable|
|197|compatibility/mapping.rs|resolve_alias(raw, namespace, edition, temporal_query, budget): preserve raw bytes and leading zeros; query versioned index; return zero, one or multiple candidates explicitly|reused code without date ambiguous|
|199|identity/authority.rs|validate_authority_id(id, namespace): delegate shared identifier validation; identity distinct from competence; immutable revisions|rename retains ID, succession distinct|
|203|registry/validation.rs|validate_candidate(records, budget): validate schema, unique revision binding, endpoints, intervals, namespace authority and typed graph constraints; construct immutable candidate only on success|same revision different bytes rejected|
|205|territory/relationships.rs|validate_relationships(edges, temporal_query, budget): filter active edges; detect cycles in strict containment via iterative graph traversal; preserve reciprocal nonhierarchical edges|containment cycle rejected, overlap retained|
|206|validity/bitemporal.rs|visible(revision, effective, knowledge): independent half-open effective and recorded intervals; explicit open ends; exclude later corrections from earlier as-known queries|retroactive correction excluded before cutoff|

Facade files FC-194 applicability/mod.rs, FC-196 authority/mod.rs, FC-198 compatibility/mod.rs, FC-200 identity/mod.rs, FC-202 registry/mod.rs, FC-204 territory/mod.rs, FC-207 validity/mod.rs and FC-201 jurisdiction/mod.rs expose reviewed children only; no duplicated algorithms. FC-452 specification, FC-453 JSON vectors, FC-454 Rust contract tests remain existing candidates. Exact shared type exports, complete mapping of expanded feature families to files, and compiled interfaces remain freeze blockers.

## Acceptance trace
- JUR-A01: Repository and governance — independent assurance; open.
- JUR-A02: Consumer verification — external integration; open.
- JUR-A03: Canonical identity — independent assurance; open.
- JUR-A04: Country and territory — independent assurance; open.
- JUR-A05: Administrative hierarchy — independent assurance; open.
- JUR-A06: Authority identity and scope — independent assurance; open.
- JUR-A07: Legal systems — independent assurance; open.
- JUR-A08: Supranational relationships — independent assurance; open.
- JUR-A09: Special jurisdictions — independent assurance; open.
- JUR-A10: Customary references — independent assurance; open.
- JUR-A11: Maritime and extraterritorial — independent assurance; open.
- JUR-A12: Functional jurisdictions — independent assurance; open.
- JUR-A13: Standards mappings — independent assurance; open.
- JUR-A14: Recognition claims — independent assurance; open.
- JUR-A15: Treaties — independent assurance; open.
- JUR-A16: Bitemporal model — independent assurance; open.
- JUR-A17: Resolution — independent assurance; open.
- JUR-A18: Registry and namespace — independent assurance; open.
- JUR-A19: Source inventory — independent assurance; open.
- JUR-A20: Licensing — independent assurance; open.
- JUR-A21: Security — independent assurance; open.
- JUR-A22: Offline and recovery — independent assurance; open.
- JUR-A23: Currency integration — external integration; open.
- JUR-A24: Financial Instruments integration — external integration; open.
- JUR-A25: Units and Commodities integration — external integration; open.
- JUR-A26: Taxation migration — external integration; open.
- JUR-A27: Compliance migration — external integration; open.
- JUR-A28: Tenancy integration — external integration; open.
- JUR-A29: Security integration — external integration; open.
- JUR-A30: Accounting integration — external integration; open.
- JUR-A31: Ledger nonduplication — independent assurance; open.
- JUR-A32: Acyclic graph — independent assurance; open.
- JUR-A33: File specifications — independent assurance; open.
- JUR-A34: Verification specifications — independent assurance; open.
- JUR-A35: Independent D4 assessment — final system assessment; open.

## Consolidated feature coverage and original confirmation
The following sections incorporate the existing recovery evidence into this standalone candidate. Historical proposed names are not admitted paths.

# B275 — Jurisdiction original recovery 01
Source: rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md; pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 0d6c56d878649ac717061b1866a3c49567cf1ccf. Characters 1–15000 of 103860; next 15001. Semantic digest, not verbatim recovery.

Original historical baseline f54657152668fa897240979147a642a45b78ade8. Historical findings only: taxation rates.rs uses jurisdiction strings, first match, string dates and default percentages (VAT20, GST10, sales8, withholding15, corporate/income25, capital gains20, unknown20). Compliance regulation.rs stores jurisdiction text; accounting taxes.rs owns book-specific effective-dated rules; tenancy organisation.rs owns memberships and books; security zero_trust.rs owns policy evaluation; common dates/currencies and ledger-core interfaces remain authoritative in their respective scopes. No fresh inspection of these source files in this batch. External migration evidence, not Common dependencies.

Original objectives: universality, extensibility, historical integrity, sovereignty, offline-first, neutrality, interoperability, determinism, modularity, security, scalability, localisation, traceability, resilience, longevity, accessibility, privacy. No arbitrary jurisdiction counts; no unnecessary personal location collection. Basic recognition independent of monetisation.

Distinct concepts: country, state, territory, administrative division, jurisdiction, authority, legal system, regulatory regime, economic zone, tax jurisdiction, customs territory, monetary jurisdiction, governing law, legal venue. Independent identities and explicit relationships. Coverage: national, subnational, supranational, special, functional, historical, maritime, transnational, indigenous/customary, private/custom references. Not restricted to UN or ISO3166. Preserve competing claims, partial recognition, dependencies and overlaps with source attribution, effective dates and recognition context; unresolved status explicit. Private classifications do not imply public legal authority.

Proposed reconciliation: Jurisdiction owns identity, territory and authority reference definitions, historical relationships and legal-system metadata; root Common generic identifiers and temporal primitives; Calendar specialist interpretation; Currency monetary identity. Taxation owns tax calculations, Regulatory/Compliance obligation evaluation, Security/Access Control authorization, Accounting recognition, Ledger Core journal invariants. No consumer imports, registrations or hardcoded consumer lists. Original separate vimbai_jurisdiction package not approved; ADR-003/R1 collective decision pending. Ownership matrix continues next page. No new graph edges or canonical contract changes; all seven implementation gates remain open. No Rust tests or source changes. Candidate validation: overlapping functional scopes must not collapse into one country identity; competing claims remain attributed; private reference cannot assert public authority. Expected tests only.


# Jurisdiction original recovery 02 — B276

Source: rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 0d6c56d878649ac717061b1866a3c49567cf1ccf; characters 15001–30000 of 103860. Semantic digest, not verbatim recovery.

## Ownership
Jurisdiction owns identity, country/territory, administrative divisions, relationships, authority references, legal-system classification, history, scope matching, country-code mappings and regulatory authority references. Currency owns currency and legal-tender relationships referencing jurisdiction; Money arithmetic; FX exchange calculation (physical owner pending); Units measurement; Commodities definitions; Financial Instruments terms; Tenancy organisations; Identity personal identity; relevant domains residence/domicile evidence; Taxation rates/calculations/residency; Accounting recognition and standards implementation; Compliance evaluation; Security/RBAC/ABAC access decisions; applicable security/compliance sanctions enforcement; Ledger Core recording; storage transactions; sync distribution; Common/Calendar temporal arithmetic. No reverse domain imports or new Cargo edges.

## Coverage and semantics
Africa, Asia, Europe, North America, South America, Oceania, Antarctica, international waters and outer space. Geography for discovery, not identity. No per-country Rust implementations. National attributes: canonical ID, official names, aliases, codes, political structure, legal systems, divisions, authorities, memberships, territorial scope, predecessors, attributed recognition, effective period. Country, sovereignty and control distinct. Arbitrary administrative depth; federal/devolved/confederated/autonomous arrangements; multiple authorities. AU, EU, EAC, SADC, AfCFTA, SACU, ASEAN, MERCOSUR, CARICOM and international organisations are examples, not hardcoded registry membership. Preserve legal basis, scope, exceptions and effective dates. Membership does not imply applicability. Special zones, free ports, bonded areas, financial centres, special tax districts, treaty areas and autonomous territories retain independent identity. Customary/indigenous authority claims retain source and nature, not presumed universal powers. Maritime/aviation/extraterritorial coverage: territorial waters, contiguous zones, EEZ, continental shelves, international waters, vessel/aircraft registration, airspace, extraterritorial scope, diplomatic arrangements, installations, space objects. Location is not jurisdiction.

## Recovered candidate files
All groups include mod.rs; filenames below have .rs suffix. Original root Cargo.toml, README.md, JURISDICTION-DESIGN.md, CHANGELOG.md; src/lib.rs and error.rs.
- identity: jurisdiction_id, definition_id, territory_id, country_id, authority_id, legal_system_id, regime_id, namespace, external_identifier, canonical_identity, identity_resolution, collision.
- definition: jurisdiction, jurisdiction_definition, jurisdiction_kind, jurisdiction_name, jurisdiction_alias, jurisdiction_status, definition_version, effective_period, legal_basis, extensions.
- classification: classification, classification_system, classification_node, classification_graph, membership, mapping, validation.
- geography: geographical_reference, continent, region, subregion, territory_reference, geographical_scope, coordinate_reference, geometry_reference, boundary_reference, boundary_version, spatial_relationship, spatial_evidence.
- countries: country, country_definition, country_name, country_code, country_status, country_relationship, historical_country.
- territories: territory, territory_definition, territorial_scope, territorial_status, dependent_territory, autonomous_territory, overseas_territory, administered_territory, territorial_claim, overlapping_claim, territorial_relationship.
- administrative: division, division_kind, division_code, division_definition, hierarchy, administrative_scope, administrative_authority, subdivision_mapping, local_government.
- political: political_entity, sovereignty_reference, recognition_claim, recognition_source, governance_structure, constitutional_reference, federal_relationship, autonomy_reference, effective_control_reference.
- authorities: authority, authority_definition, authority_kind, authority_scope, authority_mandate, authority_relationship, delegation, succession; governmental/national, governmental/regional (partial).

## Proposed reconciliation and verification candidates
Reuse root identity, namespace, revision, temporal and error contracts; generic classification graph/mapping algorithms belong to Classification, not duplicated. Relationship-specific constraints: reject containment cycles, allow legitimate reciprocal relationships. Geometry references and supplied spatial evidence do not imply a GIS engine or personal tracking. Candidate cases: code reuse across revisions, same territory with multiple functional authorities, expired treaty membership, overlapping claims with distinct sources, arbitrary-depth hierarchy under explicit resource budget, private namespace cannot overwrite public authority. No Rust tests executed. Package and signatures pending ADR-003/R1 and collective approval. Existing contracts and routes unchanged; Accounting and Ledger Core untouched. Next offset 30001.


# B277 Jurisdiction recovery 03
Source: JURISDICTION-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 0d6c56d878649ac717061b1866a3c49567cf1ccf, characters 30001–45000 of 103860. Semantic digest, not verbatim. Original candidate paths below; leaf names denote Rust files; each module has mod.rs.

- authorities/governmental: municipal, administrative; regulatory: financial, banking, securities, insurance, pensions, competition, privacy, environmental, labour, sectoral; fiscal: revenue_authority, customs_authority, fiscal_authority; monetary: central_bank, monetary_authority; judicial: court_reference, tribunal_reference, arbitration_reference.
- legal_systems: legal_system, legal_system_definition, legal_family, legal_source, legal_basis, common_law_reference, civil_law_reference, customary_law_reference, religious_law_reference, mixed_system_reference, statutory_reference, judicial_reference, legal_system_relationship.
- jurisdiction_types: territorial, personal, subject_matter, functional, exclusive, concurrent, delegated, extraterritorial, treaty_based.
- supranational: supranational_entity, regional_union, economic_union, customs_union, monetary_union_reference, membership, delegated_competence, treaty_reference, relationship.
- special_jurisdictions: special_administrative_region, autonomous_region, special_economic_zone, free_trade_zone, export_processing_zone, free_port, bonded_area, financial_centre, special_tax_district, treaty_area.
- customary: customary_jurisdiction, traditional_authority, indigenous_jurisdiction, customary_scope, recognition_reference.
- maritime: maritime_zone, territorial_waters, contiguous_zone, exclusive_economic_zone, continental_shelf, international_waters, flag_state_reference, maritime_authority.
- aviation: airspace_reference, registration_jurisdiction, aviation_authority.
- extraterritorial: extraterritorial_scope, diplomatic_reference, immunity_reference, international_installation, space_registration_reference, treaty_scope.
- functional/taxation: tax_jurisdiction, tax_authority_reference, tax_regime_reference, fiscal_scope, tax_treaty_reference, special_tax_area; customs: customs_territory, customs_union, customs_authority_reference, customs_regime_reference, customs_scope; monetary: monetary_jurisdiction, monetary_authority_reference, monetary_scope; financial: financial_jurisdiction, banking_scope, securities_scope, insurance_scope, financial_regulator_reference; judicial: judicial_jurisdiction, court_scope, tribunal_scope, venue_reference; labour: labour_jurisdiction, employment_scope; environmental: environmental_jurisdiction, resource_authority_scope; data_protection: privacy_jurisdiction, data_protection_authority, territorial_scope_reference.
- regimes: regime, regime_id, regime_kind, regime_reference, regime_scope, regime_version, regime_relationship, legal_basis_reference.
- relationships: relationship, relationship_kind, relationship_graph, parent, child, containment, overlap, membership, delegation, association, recognition, succession, precedence_reference, validation.
- scope: jurisdiction_scope, geographical_scope, personal_scope, subject_scope, activity_scope, sector_scope, temporal_scope, scope_constraint, scope_exception, scope_match.
- context: jurisdiction_context, incorporation_reference, residence_reference, domicile_reference, citizenship_reference, tax_residency_reference, establishment_reference, transaction_location, asset_location, service_location, delivery_location, governing_law_reference, venue_reference, data_location_reference, context_evidence.
- resolution: resolver, resolution_request, resolution_result, identity_resolution, code_resolution, name_resolution, territorial_resolution, historical_resolution, scope_resolution, candidate, ambiguity, conflicting_claim, resolution_evidence.
- recognition: recognition_claim, claimant_reference, recognition_position, disputed_status, competing_claim, source_perspective, claim_history.
- treaties: treaty_reference, agreement_reference, party_reference, participation_status, territorial_application, reservations_reference, effective_period, withdrawal_reference.
- standards: standard_reference, standard_version, external_mapping; iso_3166: alpha2, alpha3, numeric, subdivisions, formerly_used, mapping, validation; un_m49: country_area_code, region, mapping; un_locode: location_reference, jurisdiction_mapping; gleif: jurisdiction_mapping; national: administrative_codes, authority_codes; cross_reference: equivalence, mapping_validation.
- temporal: effective_period, publication_time, knowledge_time, temporal_query, temporal_relationship, date_integration.
- historical: historical_jurisdiction, historical_country, historical_territory, historical_authority, historical_boundary, historical_code, predecessor, successor, timeline, historical_lookup.
- lifecycle: establishment, activation, renaming, boundary_change, authority_change, subdivision, merger, dissolution, succession, withdrawal, lifecycle_event.
- localisation: locale_reference, official_name, localised_name, historical_name, alternative_name, transliteration, regional_alias, display_metadata.
- registry: registry, registry_reader, registry_builder, registration, catalogue, lookup, query, pagination; indexes: identity, country_code, name, territory, authority, classification, relationship, temporal; snapshots: snapshot, snapshot_id, manifest, comparison, retention; federation: registry_identity, namespace_authority, conflict, reconciliation; overlays: local, organisation, private, resolution.
- discovery: search, filter, name_search, code_search, territory_search, authority_search, historical_search, ambiguity.
- custom: custom_reference, custom_namespace, administrative_overlay, private_scope, registration, validation.
- validation: identity, definition, country, territory, administrative, authority, legal_system, relationship, scope, context, recognition, treaty, temporal, standards, registry, validation_report.
- provenance: source_reference, publication, authority_reference, legal_basis_evidence, territorial_evidence, relationship_evidence, verification_status, licensing, source_history.
- integrity: canonical_representation, digest_reference, signature_envelope, manifest_validation, verifier, integrity_report.
- interoperability: canonical_schema, schema_version, external_mapping, import, export, json, csv, reference_data_mapping.
- compatibility: legacy_country_code, legacy_jurisdiction_string, legacy_authority_name, legacy_tax_reference, legacy_compliance_reference, migration_mapping, compatibility_report.
- updates: update_package, update_manifest, change_set, delta, staging, verification, activation, rollback, conflict, recovery.
- diagnostics: registry_health, coverage_report, relationship_consistency, temporal_consistency, unresolved_claims, integrity_status, diagnostic.
- data partial: README.md; geographical/africa (northern_africa, western_africa, central_africa, eastern_africa, southern_africa); asia (eastern_asia, southern_asia, central_asia, western_asia, south_eastern_asia); europe (northern_europe, western_europe, eastern_europe, southern_europe); north_america (northern_america, central_america, caribbean); south_america; oceania (australia_and_new_zealand, melanesia, micronesia, polynesia); antarctica; transnational. Other data directories: countries, territories, administrative_divisions, authorities (governmental, regulatory, fiscal, monetary, judicial), legal_systems, supranational, special_jurisdictions, customary, maritime, aviation.

## Proposed reconciliation
Single regime identity, recognition claim, geographical scope, historical definition, authority reference, legal basis and identity resolver. Typed relationship semantics and shared temporal contracts. Reuse generic Classification, Standards, Internationalisation, root encoding and cryptography; no new dependency admission. Functional categories are reference semantics not business engines; extensible validated definitions. Caller supplies context evidence; no determination of residency or legal obligations. Candidate outcomes resolved, ambiguous, conflicting, unresolved; pin immutable snapshots. Private overlays use generic namespaces, cannot impersonate public authority. Treaty membership is not universal applicability. Consumer-specific legacy adapters remain migration evidence; generic mapping only in Common. Persistent activation, rollback, distribution and recovery external. Geographical partitions must not duplicate canonical identities. No Accounting or Ledger Core changes. No Rust tests executed. Final placement, signatures, precedence and approval pending. Next offset 45001.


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


# B279 — Jurisdiction original recovery 05
Source: rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 0d6c56d878649ac717061b1866a3c49567cf1ccf; characters 60001–75000 of 103860. Next 75001. Semantic recovery, not verbatim copy.

## Recovered sections 27–43 (partial)
Context: citizenship, residence, domicile, tax residency, incorporation, establishment, operations, asset location, transaction location, service location, delivery location, governing law, legal venue, data location, regulatory jurisdiction. Validate supplied references, not underlying personal or organisation records. Cross-border commodity purchase illustrative; no single jurisdiction assumed.
Original JurisdictionResolver trait: fn resolve(&self, request: &JurisdictionResolutionRequest) -> Result<JurisdictionResolution, JurisdictionError>. Nine outcomes: Resolved, Multiple candidates, Overlapping scopes, Ambiguous, Conflicting claims, Unknown, Historical only, Insufficient evidence, Not applicable. Scope matching is not legal opinion or tax applicability.
Original RecognitionClaim fields claimant: AuthorityReference, subject: TerritoryReference, position: RecognitionPosition, effective_period: EffectivePeriod, provenance: ClaimProvenance. Distinguish territorial claims, effective administration, international recognition, legal assertions, historical claims, source-specific classifications. Legitimate attributed disagreement is not registry corruption.
Five temporal dimensions effective, publication, knowledge, recording, withdrawal. Bitemporal queries: what applied and what was known. Preserve historical revisions and succession. Southern Rhodesia, Rhodesia, Zimbabwe Rhodesia, Zimbabwe illustrative, not complete chronology or equivalent recognition.
Treaty attributes: stable identity, versioned name, parties, signature date, party-specific ratification, entry into force, territorial application, reservations, withdrawal, amendments, provenance. No treaty interpretation or tax benefits computation.
Spatial references: versioned geometry, territorial and administrative boundaries, overlapping claims, containment; preserve dataset edition, perspective, date, uncertainty. Coordinates not conclusive evidence of residence, citizenship, domicile or legal jurisdiction. No GIS engine.
Calendar references only: timezone, holidays, business and fiscal calendars. Common/Calendar compute temporal arithmetic, transitions and day counts; Accounting manages periods. IFRS, IFRS for SMEs, IPSAS, national GAAP, Islamic frameworks; jurisdiction alone does not select framework; entity type, accountability, listing, sector, reporting purpose and law may matter. Accounting owns recognition, measurement, presentation, disclosure and selection.
Ledger Core owns double entry, balancing, recording invariants, hash chains, reversal; ledger/storage durability, ledger services idempotent posting, ledger/accounting balances. Illustrative external metadata transaction ID, jurisdiction ID, definition revision, snapshot ID, rule reference, effective date, evidence reference. No silent historical rewrite or Ledger Core schema change.
Tenancy owns organisations/books and actual associations; multiple jurisdictions do not require duplicate tenants. Identity/application obtain evidence; Jurisdiction validates references; RBAC/ABAC supply permissions/attributes; Security evaluates; enforcement handles request. Client assertion is not authoritative merely because identifier exists.
Compliance owns obligations, assessment, status, risk, monitoring, reporting, evidence evaluation; Jurisdiction supplies identities, authorities, frameworks, regimes, scopes, history and provenance. Absence of evidence is not evidence of compliance. Data sovereignty references storage, processing, establishment, controller/processor jurisdictions, data protection authorities, cross-border processing, territorial scope. No independent transmission of personal location.
Currency issuing/monetary/legal tender references; Instruments issuer/governing law/listing/regulatory; Units national measurement/metrology; Commodities origin/customs/geographical indication/regulatory; Money no jurisdiction-dependent arithmetic; Ledger metadata only. No reverse consumer imports. Intelligence partial: unknown code, ambiguous name, historical mismatch, authority mismatch, tax reference mismatch.

## Proposed reconciliation (not approved interfaces)
Generic extensible context, pinned snapshots and explicit resource budgets; distinguish multiple valid matches from ambiguity, competing claims and computational errors. Separate attributed disagreement from invalid data and integrity failure. Shared temporal primitives, distinct publication/knowledge/recording semantics; immutable historical evidence. No GIS, identity collection, legal reasoning, tax, compliance or security enforcement. Consumer examples are external migration evidence only. No new dependency edges or implementation admission. Accounting and Ledger Core untouched. Preserve all existing canonical contracts and gates. No Rust tests executed. Physical placement, public signatures, normative precedence and owner approval pending.


# B280 Jurisdiction recovery 06
Pinned commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 0d6c56d878649ac717061b1866a3c49567cf1ccf; JURISDICTION-DESIGN.md characters 75001–90000/103860. Semantic digest, not verbatim.
Intelligence: unknown, ambiguous, historical mismatch, authority mismatch, tax mismatch, currency inconsistency, territorial inconsistency, treaty inconsistency, data-location inconsistency, missing evidence. OCR Zimbabwe/Harare/ZIMRA/USD; extraction confidence separate from authoritative evidence and document authenticity.
Sources: ISO, UN Statistics, UN treaties, governments, gazettes, statistical authorities, central banks, revenue authorities, customs authorities, financial regulators, regional institutions, archives, authorized spatial datasets. Preserve source, publication, effective period, verification and licensing. No unauthorized redistribution.
Registry layers: global baseline, international, national, regional, functional, historical, local, organisation, federated. Local resolution independent of central service.
Original JurisdictionRegistry methods all &self: jurisdiction(id:&JurisdictionId,query:&TemporalQuery)->Result<JurisdictionDefinitionRef,JurisdictionError>; resolve(request:&JurisdictionResolutionRequest)->Result<JurisdictionResolution,JurisdictionError>; authorities(query:&AuthorityQuery)->Result<AuthoritySearchResult,JurisdictionError>; relationships(query:&RelationshipQuery)->Result<RelationshipSearchResult,JurisdictionError>; snapshot_id()->&RegistrySnapshotId. Independent of database, transport, topology.
Offline: country, division, identifier, authority, historical lookup, relationship validation, custom references, local integrity verification, local import. New data acquisition online or offline import. Freshness distinct from validity.
Update stages: authorized acquisition, provenance/rights, schema, identities/codes, authority/territory/history validation, preserve competing claims, immutable candidate, integrity/compatibility, transactional activation, retention/recovery. Failure preserves active snapshot; external crypto/storage/sync.
Threats: identity substitution, forged authority, territorial manipulation, historical tampering, malicious packages, namespace contamination, false claims, malicious scope expressions, downgrade, resource exhaustion, unauthorized modification, location exposure, failed activation, untrusted context. Safe Rust forbid unsafe_code; no duplicate auth/crypto/RBAC/ABAC/ledger security.
Scalability: indexed identities, versioned codes, multilingual names, authority/scope, temporal and graph indexes; immutable concurrent readers; atomic activation; streaming/pagination; scoped overlays; resource-aware loading; external sync; isolated package validation. No arbitrary cardinality/depth caps; explicit budgets.
41 errors: UnknownJurisdiction, UnknownCountry, UnknownTerritory, UnknownAuthority, UnknownLegalSystem, UnknownRegime, UnknownTreaty, UnknownAdministrativeDivision, UnknownExternalCode, AmbiguousJurisdiction, AmbiguousCountryName, AmbiguousAuthority, AmbiguousTerritory, InvalidIdentifier, IdentityCollision, NamespaceConflict, InvalidDefinition, InvalidClassification, InvalidTerritorialScope, InvalidAuthorityScope, InvalidLegalSystemReference, InvalidRelationship, HierarchyCycle, InvalidTemporalPeriod, InvalidHistoricalReference, InvalidTreatyReference, InvalidRecognitionClaim, UnsupportedClassificationMapping, ConflictingJurisdictionClaims, InsufficientEvidence, MissingJurisdictionContext, UnsupportedSchema, UnsupportedExtension, DefinitionNotFound, SnapshotNotFound, UntrustedSource, IntegrityFailure, SignatureVerificationFailure, RegistryUpdateRejected, ResourceBudgetExceeded, CompatibilityFailure. Typed localizable reproducible errors; no default country.
Legacy: Zimbabwe canonical; ZW/ZWE ISO; Harare context; EU supranational; Congo ambiguous; Georgia potentially ambiguous; Unknown unresolved; empty missing. Preserve original evidence, no modern reinterpretation.
M1–M27: discovery, governance, representations, identity, country/territory, authorities, administration, legal systems, codes, temporal/history, functional references, baseline, scope, provenance/updates, legacy mappings, Taxation, Compliance, Tenancy, Currency, Instruments, Units/Commodities, Security, Accounting, Ledger nonduplication, API/persistence/application, duplicate retirement, independent verification. Section 54 starts book examples.
Proposed reconciliation: generic scoped namespaces, no consumer registration or reverse imports; explicit source authority and dates, no universal precedence hierarchy. Shared provenance/integrity/temporal/error/resource contracts; one resolver; deterministic pagination and explicit completeness. Competing claims distinct from operational failures. Offline trust material required. Candidate validation internal, persistent activation/distribution external. Consumer migration outside independent Common readiness. No new edges, no contract changes, no Rust changes or tests. Physical ownership/signatures pending approval. Accounting and Ledger Core untouched. Next offset 90001.


# Final original confirmation — B281
Source commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 0d6c56d878649ac717061b1866a3c49567cf1ccf; characters 90001–103860. All 62 numbered sections inspected cumulatively. Book examples are not consumer registrations; basic recognition independent of subscription. Continuous accounting external. Twelve invariants: identity, temporal correctness, historical integrity, authority scope, territorial distinction, relationship semantics, neutrality, determinism, provenance, isolation, offline, security. Twenty-four suites: identity, countries, territories, administrative, authorities, legal systems, supranational, special jurisdictions, historical, temporal, recognition, treaties, scope resolution, localisation, registry, security, concurrency, recovery, offline, compatibility, property, fuzz, scale, integration. Seven 100% targets: approved ISO3166 parts 1/2/3, UN M49, baseline coverage, historical preservation, provenance. Ten zero targets: duplicate IDs, silent substitutions, unattributed claims, invalid hierarchy cycles, unauthorized overwrites, unsafe Rust, duplicate tax/compliance/ledger engines, arbitrary counts. Coverage against approved datasets only. Eighteen file contract sections: PURPOSE STATUS SCOPE NON_SCOPE PUBLIC_CONTRACTS DEPENDENCIES INVARIANTS DATA_MODEL TEMPORAL_SEMANTICS ERROR_SEMANTICS SECURITY PRIVACY CONCURRENCY RESOURCE_MANAGEMENT COMPATIBILITY VERIFICATION ACCEPTANCE_CRITERIA FREEZE_CRITERIA. Original 35 criteria retained in consolidated design. Original package proposal unapproved. Historical audit status not current implementation evidence.


## Existing contract evidence
# Authority and validity

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

Authority and territory identities are separate opaque references. A territorial relationship is a typed edge with provenance, effective interval and recorded interval; overlapping claims are retained, not resolved by insertion order. Containment must be acyclic. An instrument reference binds issuer, edition, scope and source; it does not establish enforceability. Query effective date t and knowledge date k independently using half-open intervals. A later correction cannot appear in an earlier as-known result. Missing coverage is unresolved, not a default country. Compliance and Taxation decide applicability using qualified evidence; Common never issues legal conclusions. Offline snapshots are immutable and versioned. Acceptance: overlapping claims, renamed authority, repealed instrument, reused code, retrospective correction, dangling reference and containment cycle.


## Batch 67 — Reference lifecycle reconciliation

Authority claims retain competing sources and dated applicability; precedence policy is explicit and versioned.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


## Batch 111 — Jurisdiction authority refinement

Fresh full source: `rust/crates/domains/taxation/src/rates.rs`, pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `e2312166f5f632813cfb632680fbef19cf6a16b9`. `default_rate` returns 20 for unknown tax types; `applicable` chooses first matching row; `flag_is_on` defaults malformed/missing to true; `covers` compares date prefixes with inclusive end; `split` rounds to two decimals; `percent_for` uses default table when absent. Preserve exact Money arithmetic and gross/net conservation, not silent defaults. No fresh jurisdiction Rust implementation inspected. These are design requirements, not legal conclusions or implemented fixes.

## Boundary
Jurisdiction owns scoped authority claims, territory relationships and applicability candidates. Taxation owns tax rules and rate choice; Standards owns adoption; Accounting owns recognition; Security verifies authority evidence; Storage persists immutable snapshots; Calendar owns date validation. No automatic legal precedence, geopolitical adjudication, tax rate invention or posting. Legacy inclusive date end must be converted explicitly to exclusive next day using Calendar; overflow or unknown convention fails. Missing active flag must not grant eligibility. Unknown jurisdiction is not global applicability. Multiple applicable authorities remain distinct until domain policy resolves them.


- FC-193: Return a sorted set of scoped candidate claims with reasons and unresolved evidence; overlapping authorities are not a precedence rule. Require subject, activity, territory, effective time and knowledge cutoff; missing required context is indeterminate.
- FC-194: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-195: Bind issuer identity, instrument revision, scope, source digest and effective/recorded intervals. Revocation is a new revision; authentication is external Security evidence, not inferred from a digest.
- FC-196: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-197: Resolve aliases by namespace, edition and effective time. Preserve leading zeros; ambiguous or missing mappings are typed outcomes, never a country fallback.
- FC-198: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-199: Use shared identity semantics FC-053–058 as candidates, not a new ID generator. Rename retains ID; succession is a relationship, not identity equality.
- FC-200: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-201: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-202: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-203: Validate all endpoints, unique revision bindings, interval order and containment acyclicity before publishing immutable snapshot. Distinct competing claims are valid data; contradictory same-revision bytes are conflict.
- FC-204: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.
- FC-205: Distinguish containment, overlap, succession and claimed authority edges. Only strict containment must be acyclic at a common effective/knowledge slice; do not erase disputed claims.
- FC-206: Use validated Calendar dates and shared temporal primitives; half-open effective and recorded intervals with explicit open end. Select by both cutoffs; equal-ranked conflicting revisions are ambiguous, never input-order selected.
- FC-207: Expose only reviewed child contracts listed in the canonical register; no policy defaults, duplicate types, storage access or independent selection algorithm. Compile/export tests required.

See `assurance/JURISDICTION-AUTHORITY-INTERFACE-CLOSURE.md`. 144 synthetic assertions passed; no Rust tests, no new edges, no D4 promotion.


## Existing contract evidence
# Authority Claim Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md` blob `0d6c56d878649ac717061b1866a3c49567cf1ccf`. Opening section inspected only; full comparison pending.

## Ownership
Tax and compliance decide applicable rules; jurisdiction supplies references.

## Interface
Input: JurisdictionId, authority claim, effective date, source edition.
Output: Set of sourced claims with validity and conflict status.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Conflicting claims remain explicit; no automatic legal applicability decision. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test overlapping territories, historical boundary changes, competing claims and unavailable offline editions. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the jurisdiction reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.


## Batch 66 — Temporal and historical qualification

TC-04 requires authority validity and knowledge cutoff independently; unresolved conflicting claims return ambiguity.


## Existing contract evidence
# Batch 153 — Jurisdiction, classification and standards prerequisites

Archive-based assessment; no fresh source retrieval. Seven original anchors, six distinct consumers. All remain open.

## FC-199 — Common identifiers

Original: | FC-199 `src/jurisdiction/identity/authority.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 111 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Authority identity is namespaced and distinct from legal competence; require authority evidence and namespace FC-054. Acceptance: Same local ID in two namespaces stays distinct; unknown competence is not permission. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## FC-205 — Common identifiers

Original: | FC-205 `src/jurisdiction/territory/relationships.rs` | Common identifiers → provider candidate: FC-135 src/primitives/identifiers/mod.rs | 111 | Bind exact export of FC-135 `src/primitives/identifiers/mod.rs`; prove Common identifiers semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-053 `src/primitives/identifiers/representation.rs`. Territory edges reference stable typed endpoints; relationship kind and validity are explicit; reject cycles only for relations defined as acyclic. Acceptance: Containment cycle fails; overlapping jurisdiction does not imply containment. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.

## FC-206 — Common temporal

Original: | FC-206 `src/jurisdiction/validity/bitemporal.rs` | Common temporal → provider candidate: FC-142 src/temporal/mod.rs | 111 | Bind exact export of FC-142 `src/temporal/mod.rs`; prove Common temporal semantics with valid and invalid input; compile consumer with declared features. |

Candidate leaf FC-079 `src/temporal/interval.rs`. Use independent effective and recorded intervals, with FC-076 instant and explicit cutoff; competing claims remain ambiguous. Acceptance: Retroactive claim not visible before recorded cutoff. Require typed invalid/ambiguous evidence errors and budget propagation; compile consumer and qualify dependency before admission.



## Freeze blockers
Resolve shared type bindings, expanded feature-to-file dispositions, exact signatures, normative precedence, dataset rights and owner approval. No Rust tests executed. No production readiness claim.


## B283 — Normative feature allocation and interface refinement
This section supersedes conflicting illustrative module layouts and operation names in the historical evidence above, subject to collective approval. Approved governance and canonical FC register remain controlling. No new physical file or dependency is admitted. The following allocations are proposed within existing paths; the broad original tree is a feature taxonomy, not a requirement for duplicate files.

| Feature family | Canonical owner | Representation and operation |
|---|---|---|
| Country, territory, jurisdiction, administrative division, authority, legal system, regime, treaty and snapshot identities | FC-199 | Distinct typed wrappers around shared namespaced identity; validated construction, no code-as-identity |
| Definitions, names, aliases, status, extensions, historical revisions | FC-203 | Immutable typed records with provenance, revision and validity; aliases indexed through FC-197 |
| Geography, boundaries, spatial evidence, administrative hierarchy, political succession, sovereignty, recognition | FC-205 | Typed edges and attributed claims; geometry references only, no GIS computation |
| Supranational, customary, special, maritime, aviation, extraterritorial and functional jurisdictions | FC-203/205/193 | Data-defined kinds, relationships and scope predicates respectively; no country-specific executable branches |
| Legal systems, authority mandates, delegated competence, treaties, reservations, regimes, legal basis | FC-195 | Versioned instrument and mandate references; party-specific participation, no legal interpretation |
| Scope, context, exceptions, discovery, candidate resolution | FC-193 | Declarative predicates over supplied evidence; three-valued match, stable candidate order, no legal verdict |
| International codes, multilingual aliases, legacy mapping, interoperability | FC-197 | Edition-scoped indexes, shared classification and localization contracts; preserve original input |
| Effective, publication, knowledge, recording, withdrawal, historical selection | FC-206 | Independent temporal axes; publication/knowledge metadata distinct from recorded interval |
| Registry indexes, namespaces, overlays, schemas, validation, integrity, update candidates | FC-203 | Immutable snapshot assembly and validation; external authenticated acquisition, persistence and activation |
| Public discovery and registry interfaces | FC-201/202 and existing child facades | Re-export reviewed leaf operations, no independent resolver |
| Diagnostics, error taxonomy, budgets, compatibility | All leaves | Shared error and resource contracts; specialist reason codes; no silent defaults |
| Datasets, schemas, manifests, licenses, snapshots | Data artifacts, not Rust modules | Versioned declarative records; exact physical data paths and rights require approval |
| Documentation, verification, benchmark requirements | FC-452–454 | Specification, vectors and tests; benchmark physical placement remains unadmitted |

### Proposed semantic API signatures
Notation below is a design signature, not compiled Rust. Shared provider exports remain subject to G3; no new local implementation of shared types is permitted. All values are validated on construction and decoding. Borrowed snapshot and budget are explicit; budget is charged before work or allocation.

```rust
// FC-199: typed identity construction using shared identifier provider.
fn authority_id(id: CanonicalId) -> Result<AuthorityId, JurisdictionError>;
// FC-195: validate reference, not legal enforceability.
fn validate_instrument(reference: &InstrumentReference, snapshot: &RegistrySnapshot,
    query: &TemporalQuery, budget: &mut ResourceBudget) -> Result<InstrumentEvidence, JurisdictionError>;
// FC-197: preserve raw input, edition and temporal ambiguity.
fn resolve_alias(query: &AliasQuery, snapshot: &RegistrySnapshot,
    budget: &mut ResourceBudget) -> Result<AliasResolution, JurisdictionError>;
// FC-206: effective and recorded cutoffs are independent.
fn visible(validity: &BitemporalValidity, query: &TemporalQuery) -> bool;
// FC-205: validate typed relationships at every relevant temporal slice.
fn validate_relationships(edges: &[TerritorialRelationship],
    budget: &mut ResourceBudget) -> Result<(), JurisdictionError>;
// FC-203: all-or-nothing immutable candidate; no storage mutation.
fn validate_candidate(input: &RegistryCandidate, budget: &mut ResourceBudget)
    -> Result<RegistrySnapshot, JurisdictionError>;
// FC-193: scoped candidate facts, not a legal decision.
fn resolve(request: &JurisdictionResolutionRequest, snapshot: &RegistrySnapshot,
    budget: &mut ResourceBudget) -> Result<JurisdictionResolution, JurisdictionError>;
```

Registry trait methods jurisdiction, resolve, authorities, relationships and snapshot_id delegate to the owning leaves. Search requests include explicit namespace, temporal query, stable sort and optional continuation bound to snapshot and query digest. No continuation may be reused with a different snapshot or query. Exhaustion returns typed failure or explicitly incomplete search, never a complete authoritative answer. Resolution must preserve multiple matches, overlap, conflicting claims and missing evidence simultaneously; these facts are not mutually exclusive enum variants. Operational errors remain separate from valid unresolved outcomes.

### Validation and precedence algorithm
1. Validate schema, rights evidence, namespace and canonical revision binding; reject conflicting bytes for identical revision identity.
2. Validate references against candidate snapshot, typed endpoint constraints and nonempty ordered intervals. Historical revisions are retained.
3. For strict containment, partition effective and recorded axes at all finite endpoints, including unbounded outer slices where applicable. At each nonempty joint slice, run iterative topological validation on visible containment edges. Charge partition generation and traversal to budget; exhaustion rejects candidate without mutation. Other relationship kinds may be cyclic. This is a correctness-first reference algorithm; optimized implementations must prove equivalence.
4. Index canonical identities, aliases, scope and validity; deterministic ordering by canonical encoded identity and revision, never insertion order.
5. Scope predicates use match/no-match/unknown; conjunction returns no-match if any predicate is false, unknown if none false and any unknown. Disjunction returns match if any true, unknown if none true and any unknown. Negation preserves unknown. Missing evidence is not false. Exceptions use explicit predicates; no arbitrary executable expressions.
6. Source precedence is field-specific, explicit, versioned and scoped. Private overlays cannot replace authoritative definitions. Distinct source-attributed competing claims remain visible even when a caller requests a preferred source. No automatic political or legal precedence. Equal-ranked incompatible candidates remain ambiguous.
7. Candidate snapshot is returned only after all required checks succeed; external infrastructure authorizes and atomically activates it. Old readers retain their pinned snapshots.

### Additional acceptance vectors (required, not executed)
- Containment edges A->B and B->A in disjoint effective intervals are valid; overlapping effective AND recorded intervals reject the cycle. Overlap and recognition edges do not participate in containment cycle detection.
- Missing scope evidence remains unknown under negation. Two matching authorities with different claims are retained, regardless of insertion order.
- Same alias in two namespaces or editions remains distinct; leading zeros preserved; no date means no invented historical selection.
- A private overlay cannot replace a public definition even if its publication date is later. A digest alone cannot authenticate an issuer.
- Pagination token for snapshot S1 fails against S2; budget exhaustion never publishes partial snapshot; offline missing coverage is unresolved.
- Historical correction changes later as-known results without rewriting earlier results. Publication date does not substitute for knowledge or recording date.

### Remaining freeze decisions
This allocation covers the recovered feature families at category level, not a proven exhaustive leaf-by-leaf disposition of the original tree. Shared exact Rust type exports and provider bindings, data artifact paths, per-file full 18-section contracts, source inventory and licensing, normative owner approval and independent review remain open. No implementation, compilation or production certification claimed. Existing 35 acceptance criteria and all canonical FC and G3 routes remain intact.

## B284 — Individual file contract consolidation and shared type decisions
Proposed normative refinement of B283, subject to collective approval. Existing FC register controls physical placement. No additional dependency route is admitted. The following shared clauses apply to every file contract below and are incorporated by reference within this document, rather than repeated as boilerplate.

### Shared file contract clauses
STATUS: design candidate, not implemented or compiled. NON_SCOPE: no legal adjudication, consumer-specific policy, storage, network, cryptographic authentication, authorization or ledger posting. DEPENDENCIES: only admitted routes and qualified facade exports; unresolved routes block compilation admission. SECURITY: forbid unsafe owned Rust, validate all untrusted representations, no executable data. PRIVACY: use supplied minimal scoped evidence, never infer residence from identity or log raw sensitive context. CONCURRENCY: immutable snapshot reads, no mutable global registry; caller-owned budget; external atomic activation. RESOURCE_MANAGEMENT: charge work and reserve memory before allocation, checked counters, explicit cancellation, no fixed record count; reject incomplete authoritative validation. COMPATIBILITY: retain raw historical evidence and edition; no silent fallback or legacy retirement before qualification. ERROR_SEMANTICS: specialist context wraps shared causes, unresolved evidence is a successful typed outcome distinct from operational failure. TEMPORAL_SEMANTICS: independent effective and recorded axes; explicit open end, no current-time default. VERIFICATION: positive, negative, replay, malformed decoding, budget and cancellation cases as applicable; no executed Rust tests claimed. ACCEPTANCE_CRITERIA: satisfy file-specific invariants and relevant JUR-A criteria. FREEZE_CRITERIA: owner approval, exact provider export and canonical encoding qualification, no conflicting authority or unallocated feature, independent review. Each file row supplies PURPOSE, SCOPE, PUBLIC_CONTRACTS, DATA_MODEL and INVARIANTS in addition to these common clauses.

### Shared type binding decisions
| Semantic name in B283 | Canonical proposed binding | Constraint |
|---|---|---|
| CanonicalId | FC-053 representation via FC-135; namespace FC-054 | No new generator; typed wrappers owned by FC-199 |
| Instant and interval | FC-076 and FC-079 via FC-142 | Exact validated time; no floating epoch |
| ResourceBudget | WorkBudget, FC-102 | B283 name is illustrative only; one budget owner; no new route admitted |
| JurisdictionError | Specialist contextual error over FC-047/049/050/051/052 | Preserve cause, distinguish unresolved result from failure; exact export placement pending |
| AuthorityIdentity | AuthorityId plus immutable definition evidence | Not an alias for competence or authentication |
| AuthorityInstrument / InstrumentReference | FC-195 record / revision-bound reference to record | Not financial instrument terms |
| ApplicabilityContext / JurisdictionResolutionRequest | FC-193 evidence / query envelope | No personal record ownership |
| ApplicabilityCandidates / JurisdictionResolution | FC-193 candidate set / result envelope | Independent conflict, overlap and completeness indicators |
| RegistrySnapshot | FC-203 immutable validated aggregate | Snapshot identity FC-199; external persistence |
| BitemporalValidity / TemporalQuery | FC-206 two intervals / two explicit cutoffs | Shared temporal primitives, no duplicate calendar |

These are semantic bindings, not verified exports. PB-036, PB-037 and PB-038 remain open. All B283 signatures using ResourceBudget shall be read as WorkBudget. Any additional required shared provider route must be qualified through G3 before admission; this document does not create one.

### Leaf-specific contracts (paths relative to src/jurisdiction)
| FC / file | Purpose and public contract | Data and invariants | Required verification |
|---|---|---|---|
| 193 applicability/context.rs | resolve(request,snapshot,budget) -> resolution or error; evaluate declarative predicates | Evidence keyed by extensible context kind; explicit unknown, match, no-match; candidates carry reasons, revision, missing evidence and completeness | Truth tables including negation, overlap, missing evidence, insertion permutations, exhaustion |
| 195 authority/instruments.rs | validate_instrument(reference,snapshot,query,budget) -> evidence or error | Issuer, revision, legal basis, scope, participation, reservations, provenance; revocation is a revision, not deletion | Wrong issuer, expired participation, revoked revision, missing authentication evidence; no enforceability verdict |
| 197 compatibility/mapping.rs | resolve_alias(query,snapshot,budget) -> alias outcome or error | Raw input, namespace, scheme edition, normalized search key, validity; preserve leading zeros and ambiguity | Reused codes, historical aliases, unknown code, Unicode aliases, no default country |
| 199 identity/authority.rs | authority_id(shared_id) -> typed ID or error; analogous validated typed wrappers | Distinct jurisdiction, country, territory, division, authority, legal system, regime, treaty, definition and snapshot identities; no code-as-ID | Cross-kind mismatch, namespace collision, rename stability, succession distinct from equality |
| 203 registry/validation.rs | validate_candidate(input,budget) -> immutable snapshot or error; pinned lookup/search | Unique revision binding, typed references, provenance, rights evidence, deterministic indexes, private overlay isolation | Same revision conflicting bytes, invalid endpoint, cancellation, stale continuation, old reader stability |
| 205 territory/relationships.rs | validate_relationships(edges,budget) -> unit or error | Typed endpoints, relationship kind, attributed claim, validity, geometry reference; only strict containment acyclic per joint temporal slice | Disjoint and overlapping cycle cases, legitimate reciprocal relations, conflicting recognition, arbitrary depth under budget |
| 206 validity/bitemporal.rs | visible(validity,query) -> bool for validated inputs; select visible revisions without inventing precedence | Half-open effective and recorded intervals, explicit unbounded end, publication and withdrawal evidence distinct | Boundary equality, retroactive correction, future knowledge exclusion, invalid interval, legacy inclusive end overflow |

### Facade-specific contracts
All facades share the above clauses. PURPOSE and SCOPE: assemble the named child modules and selectively re-export their qualified public types and operations. DATA_MODEL: none independently owned. INVARIANTS: no duplicate resolver, defaults, state, policy or algorithms. PUBLIC_CONTRACTS: only reviewed exports from the listed children. VERIFICATION: compile/export and visibility tests, no reverse dependency or hidden feature requirement. Each facade has its own acceptance and freeze check against its exact child export list.
| FC | File | Child ownership |
|---|---|---|
|194|applicability/mod.rs|193|
|196|authority/mod.rs|195|
|198|compatibility/mod.rs|197|
|200|identity/mod.rs|199|
|201|mod.rs|194,196,198,200,202,204,207|
|202|registry/mod.rs|203|
|204|territory/mod.rs|205|
|207|validity/mod.rs|206|

### Verification and documentation contracts
FC-452–454 retain their existing canonical paths and roles: authority/validity specification, authority claim vectors and independent tests. Specifications describe expected outcomes, vectors pin inputs and expected results, tests consume them without implementing a competing production resolver. No new files admitted. Existing 144 synthetic reference assertions are inherited evidence only. Dataset licensing evidence must identify issuer, edition, acquisition provenance, redistribution terms, permitted use and restrictions; unknown rights block redistribution, not the design of generic reference resolution. No dataset rights verified here.

### Remaining decisions
The 15 Rust file contracts now have consolidated shared and file-specific design clauses. Exact Rust export names, canonical wire encoding, complete original leaf disposition, data artifact paths, dataset rights, collective precedence approval and independent review remain open. This is not a claim of exhaustive original-tree coverage or final freeze. No consumer-specific dependencies or changes to Accounting or Ledger Core. Preserve all 487 FC contracts, 126 G3 routes and seven open gates.

## B285 — Export, representation and reference artifact closure proposal

This section consolidates B111, B123 and B284. It specifies candidate names and representation requirements, not compiled exports or approved dependency edges. FC register and G3 admission remain controlling. External Wire owns schema-specific bytes; Jurisdiction owns validated semantic values. No independent serializer or package is introduced.

### Candidate facade export allowlist
| Facade | Candidate public names from owning leaf |
|---|---|
| FC-194 | ApplicabilityContext, JurisdictionResolutionRequest, JurisdictionResolution, resolve |
| FC-196 | AuthorityInstrument, InstrumentReference, InstrumentEvidence, validate_instrument |
| FC-198 | AliasQuery, AliasResolution, resolve_alias |
| FC-200 | JurisdictionId, CountryId, TerritoryId, AdministrativeDivisionId, AuthorityId, LegalSystemId, RegimeId, TreatyReferenceId, JurisdictionDefinitionId, RegistrySnapshotId, authority_id |
| FC-202 | RegistryCandidate, RegistrySnapshot, JurisdictionRegistry, validate_candidate |
| FC-204 | TerritorialRelationship, RecognitionClaim, validate_relationships |
| FC-207 | BitemporalValidity, TemporalQuery, visible |
| FC-201 | Explicit reexports of the above; JurisdictionError contextual envelope placement remains subject to PB-036–038 |

No glob exports, raw mutable fields or unchecked public constructors. Additional original names must be mapped to an existing owner before inclusion. Shared CanonicalId, WorkBudget and temporal primitives are not redefined. Registry methods preserve original semantic operations jurisdiction, resolve, authorities, relationships and snapshot_id; budgeted search and resolution require explicit caller WorkBudget. Exact trait lifetimes, shared error exports and provider availability remain G3 qualification items. No implicit current time or default jurisdiction.

### Semantic representation contract
| Record | Required semantic fields and validation |
|---|---|
| Typed identity | Namespace, stable opaque identifier, kind; kind mismatch rejected; display aliases not identity |
| Definition reference | Typed identity, immutable definition revision, snapshot identity; no latest substitution |
| Temporal query | Effective instant and recorded cutoff; both validated, no float epoch |
| Bitemporal validity | Two half-open intervals; explicit unbounded end; start strictly before finite end |
| Authority instrument | Issuer, revision, scope, legal basis reference, validity, provenance; participation and reservation evidence where applicable |
| Relationship | Typed endpoints, kind, validity, attribution, optional geometry reference; strict containment only subject to acyclicity |
| Alias query | Raw input, namespace, scheme edition, temporal query; normalized search key distinct from original bytes |
| Resolution | Ordered candidates, evidence references, missing evidence, conflict and overlap indicators, explicit completeness; operational errors separate |
| Snapshot | Stable identity, schema edition, source inventory, immutable revision set, provenance and integrity evidence; digest is not authentication |

External Wire schema must define field tags/order, framing, version, UTF-8 policy, presence and unknown-field handling before encoding qualification. Reject duplicate keys before map collapse, invalid UTF-8, unknown required variants, malformed intervals and wrong reference kinds. Preserve unknown optional extension bytes only when the edition explicitly permits it. Never normalize opaque IDs or discard raw aliases. Canonical ordering uses typed namespace, kind, identifier and revision under the shared ordering contract, not localized display names. Semantic equality is distinct from byte equality. Existing historical bytes and commitments remain unchanged. Budget bytes, nesting, collection work and allocation before decoding; failure yields no authoritative partial snapshot. These are requirements on the external encoding boundary, not a new Wire dependency or an approved byte format.

### Reference data artifact disposition
Original geographical, countries, territories, divisions, authorities, legal systems, supranational, special, customary, maritime, aviation, extraterritorial, functional, regimes, relationships, treaties, recognition, boundaries, historical, localisation and standards dataset families are retained as logical collection kinds, not hardcoded consumer registrations or a mandatory file per country. ISO 3166-1/2/3, UN M49, UN LOCODE and national mappings retain distinct scheme editions. Proposed logical package members: manifest, schema descriptor, source inventory, rights inventory, typed records, mapping records and integrity evidence. Physical filenames, package format and distribution paths require external reference-data/Wire approval; no data files admitted here. Each member is bound by manifest identity, edition, length and digest; authenticated issuer evidence is separate. Source rights inventory records source locator, issuer, edition, acquisition date, license identifier or text reference, permitted use, redistribution restrictions and verification evidence. Unknown or conflicting rights block redistribution; do not invent license terms. No actual datasets acquired or rights verified in this batch.

### Acceptance vectors (specified, not executed)
1. Same identifier text in two namespaces or kinds remains distinct; malformed kind fails construction.
2. Alias 001 retains leading zeros and raw bytes after lookup; Unicode search normalization does not mutate identity.
3. Missing recorded cutoff fails validation; effective end equality excludes record; historical correction preserves earlier as-known results.
4. Duplicate external field rejected before map collapse; unknown required schema edition fails; permitted optional extension survives round trip.
5. Reordered candidate input yields same semantic ordering; different snapshot continuation rejected.
6. Digest match without issuer authentication does not authorize activation; unknown redistribution rights prevent distribution.
7. Budget exhaustion or cancellation during validation produces no activated snapshot; previous readers remain stable.
8. Valid competing claims retained; identical revision with conflicting content rejected.

### Normative disposition and remaining blockers
B284 WorkBudget naming supersedes B283 ResourceBudget illustration. B285 semantic representation requirements refine earlier examples, not historical bytes. Canonical FC ownership and qualified routes take precedence over illustrative original directory trees. The original feature families are retained at category level; exhaustive leaf-by-leaf disposition is not yet established. Exact shared provider exports, external byte schema, physical data artifact placement, dataset rights, collective approval and independent review remain open. All 35 original acceptance criteria, 487 FC contracts and 126 G3 routes remain preserved. No Rust implementation or test execution, no D4 promotion, no Accounting or Ledger Core changes.

## B286 — Recovered feature inventory disposition and closure conditions
This section is a candidate normative crosswalk, based on the existing archive recovery digests B276–278, not a fresh verbatim repository comparison. All listed original source-tree groups and recovered leaf names are retained below. FC numbers refer to the existing canonical contracts; multiple numbers mean responsibility partition, not new dependency edges. A leaf name is evidence of an intended capability, not an instruction to create a separate Rust file. Generic services remain outside Jurisdiction; no new package or file admission.

| Original group | Recovered leaf inventory | Canonical disposition (FC) |
|---|---|---|
| identity | jurisdiction_id, definition_id, territory_id, country_id, authority_id, legal_system_id, regime_id, namespace, external_identifier, canonical_identity, identity_resolution, collision. | 199,197 |
| definition | jurisdiction, jurisdiction_definition, jurisdiction_kind, jurisdiction_name, jurisdiction_alias, jurisdiction_status, definition_version, effective_period, legal_basis, extensions. | 203,199,206,195,197 |
| classification | classification, classification_system, classification_node, classification_graph, membership, mapping, validation. | 203; generic Classification external |
| geography | geographical_reference, continent, region, subregion, territory_reference, geographical_scope, coordinate_reference, geometry_reference, boundary_reference, boundary_version, spatial_relationship, spatial_evidence. | 205,193 |
| countries | country, country_definition, country_name, country_code, country_status, country_relationship, historical_country. | 203,197,205,206 |
| territories | territory, territory_definition, territorial_scope, territorial_status, dependent_territory, autonomous_territory, overseas_territory, administered_territory, territorial_claim, overlapping_claim, territorial_relationship. | 203,205,193 |
| administrative | division, division_kind, division_code, division_definition, hierarchy, administrative_scope, administrative_authority, subdivision_mapping, local_government. | 203,205,197,193,195 |
| political | political_entity, sovereignty_reference, recognition_claim, recognition_source, governance_structure, constitutional_reference, federal_relationship, autonomy_reference, effective_control_reference. | 205,203,195 |
| authorities | authority, authority_definition, authority_kind, authority_scope, authority_mandate, authority_relationship, delegation, succession; governmental/national, governmental/regional (partial). | 195,199,205 |
| authorities | municipal, administrative; regulatory: financial, banking, securities, insurance, pensions, competition, privacy, environmental, labour, sectoral; fiscal: revenue_authority, customs_authority, fiscal_authority; monetary: central_bank, monetary_authority; judicial: court_reference, tribunal_reference, arbitration_reference. | 195,199,205 |
| legal_systems | legal_system, legal_system_definition, legal_family, legal_source, legal_basis, common_law_reference, civil_law_reference, customary_law_reference, religious_law_reference, mixed_system_reference, statutory_reference, judicial_reference, legal_system_relationship. | 195,203,205 |
| jurisdiction_types | territorial, personal, subject_matter, functional, exclusive, concurrent, delegated, extraterritorial, treaty_based. | 193,203 |
| supranational | supranational_entity, regional_union, economic_union, customs_union, monetary_union_reference, membership, delegated_competence, treaty_reference, relationship. | 195,205,203 |
| special_jurisdictions | special_administrative_region, autonomous_region, special_economic_zone, free_trade_zone, export_processing_zone, free_port, bonded_area, financial_centre, special_tax_district, treaty_area. | 203,193,195 |
| customary | customary_jurisdiction, traditional_authority, indigenous_jurisdiction, customary_scope, recognition_reference. | 195,193,205 |
| maritime | maritime_zone, territorial_waters, contiguous_zone, exclusive_economic_zone, continental_shelf, international_waters, flag_state_reference, maritime_authority. | 205,193,195 |
| aviation | airspace_reference, registration_jurisdiction, aviation_authority. | 205,193,195 |
| extraterritorial | extraterritorial_scope, diplomatic_reference, immunity_reference, international_installation, space_registration_reference, treaty_scope. | 193,195,205 |
| functional | tax_jurisdiction, tax_authority_reference, tax_regime_reference, fiscal_scope, tax_treaty_reference, special_tax_area; customs: customs_territory, customs_union, customs_authority_reference, customs_regime_reference, customs_scope; monetary: monetary_jurisdiction, monetary_authority_reference, monetary_scope; financial: financial_jurisdiction, banking_scope, securities_scope, insurance_scope, financial_regulator_reference; judicial: judicial_jurisdiction, court_scope, tribunal_scope, venue_reference; labour: labour_jurisdiction, employment_scope; environmental: environmental_jurisdiction, resource_authority_scope; data_protection: privacy_jurisdiction, data_protection_authority, territorial_scope_reference. | 193,195,203 |
| regimes | regime, regime_id, regime_kind, regime_reference, regime_scope, regime_version, regime_relationship, legal_basis_reference. | 195,199,205,206 |
| relationships | relationship, relationship_kind, relationship_graph, parent, child, containment, overlap, membership, delegation, association, recognition, succession, precedence_reference, validation. | 205 |
| scope | jurisdiction_scope, geographical_scope, personal_scope, subject_scope, activity_scope, sector_scope, temporal_scope, scope_constraint, scope_exception, scope_match. | 193 |
| context | jurisdiction_context, incorporation_reference, residence_reference, domicile_reference, citizenship_reference, tax_residency_reference, establishment_reference, transaction_location, asset_location, service_location, delivery_location, governing_law_reference, venue_reference, data_location_reference, context_evidence. | 193 |
| resolution | resolver, resolution_request, resolution_result, identity_resolution, code_resolution, name_resolution, territorial_resolution, historical_resolution, scope_resolution, candidate, ambiguity, conflicting_claim, resolution_evidence. | 193,197,203,206 |
| recognition | recognition_claim, claimant_reference, recognition_position, disputed_status, competing_claim, source_perspective, claim_history. | 205 |
| treaties | treaty_reference, agreement_reference, party_reference, participation_status, territorial_application, reservations_reference, effective_period, withdrawal_reference. | 195,206 |
| standards | standard_reference, standard_version, external_mapping; iso_3166: alpha2, alpha3, numeric, subdivisions, formerly_used, mapping, validation; un_m49: country_area_code, region, mapping; un_locode: location_reference, jurisdiction_mapping; gleif: jurisdiction_mapping; national: administrative_codes, authority_codes; cross_reference: equivalence, mapping_validation. | 197; generic Standards external |
| temporal | effective_period, publication_time, knowledge_time, temporal_query, temporal_relationship, date_integration. | 206; shared temporal external |
| historical | historical_jurisdiction, historical_country, historical_territory, historical_authority, historical_boundary, historical_code, predecessor, successor, timeline, historical_lookup. | 206,203,205,197 |
| lifecycle | establishment, activation, renaming, boundary_change, authority_change, subdivision, merger, dissolution, succession, withdrawal, lifecycle_event. | 206,203,205 |
| localisation | locale_reference, official_name, localised_name, historical_name, alternative_name, transliteration, regional_alias, display_metadata. | 197,203; generic Internationalisation external |
| registry | registry, registry_reader, registry_builder, registration, catalogue, lookup, query, pagination; indexes: identity, country_code, name, territory, authority, classification, relationship, temporal; snapshots: snapshot, snapshot_id, manifest, comparison, retention; federation: registry_identity, namespace_authority, conflict, reconciliation; overlays: local, organisation, private, resolution. | 203,197 |
| discovery | search, filter, name_search, code_search, territory_search, authority_search, historical_search, ambiguity. | 203,197,193 |
| custom | custom_reference, custom_namespace, administrative_overlay, private_scope, registration, validation. | 199,203,193 |
| validation | identity, definition, country, territory, administrative, authority, legal_system, relationship, scope, context, recognition, treaty, temporal, standards, registry, validation_report. | 203 orchestrates owning leaves |
| provenance | source_reference, publication, authority_reference, legal_basis_evidence, territorial_evidence, relationship_evidence, verification_status, licensing, source_history. | 203,195,205; shared evidence external |
| integrity | canonical_representation, digest_reference, signature_envelope, manifest_validation, verifier, integrity_report. | 203; crypto and authentication external |
| interoperability | canonical_schema, schema_version, external_mapping, import, export, json, csv, reference_data_mapping. | 197,203; Wire external |
| compatibility | legacy_country_code, legacy_jurisdiction_string, legacy_authority_name, legacy_tax_reference, legacy_compliance_reference, migration_mapping, compatibility_report. | 197; consumer adapters external |
| updates | update_package, update_manifest, change_set, delta, staging, verification, activation, rollback, conflict, recovery. | 203 candidate validation; activation/storage external |
| diagnostics | registry_health, coverage_report, relationship_consistency, temporal_consistency, unresolved_claims, integrity_status, diagnostic. | 203,193,205,206; operational telemetry external |

### Disposition rules
- For each inventory row, identity and revision construction belong to FC-199, alias/code mapping to FC-197, immutable definitions and indexes to FC-203, mandate/legal instrument evidence to FC-195, typed graph edges and attributed claims to FC-205, temporal selection to FC-206, and scope evaluation to FC-193. Where a group lists several owners, these rules partition the responsibilities; no owner may duplicate another's algorithm.
- Original root Cargo.toml and lib.rs are package proposals, not admitted files; retain root Common package and facade FC-201. README, CHANGELOG and original design documentation are documentation responsibilities, not runtime modules. Error envelope remains subject to PB-036–038.
- Original geographical partitions and country/authority categories become data, not executable modules. No jurisdiction-specific code or fixed category count. Original data directories in B277–278 remain logical collections under B285 reference package requirements. Physical paths and distribution rights remain unapproved.
- Original documentation categories in B278 are covered by this design and FC-452–453; original test categories are requirements for FC-454 and independent external integration evidence. Original seven benchmark scenarios (lookup, authority lookup, traversal, historical resolution, scope matching, registry loading, concurrent readers) remain performance qualification requirements; no benchmark files admitted.
- Original JurisdictionRelationshipId omitted from B285 candidate exports must be represented as a typed relationship identity under FC-199 and exposed only after collective qualification. The original TaxJurisdictionReference is a generic scoped reference specialization, not a tax engine. JurisdictionDefinition must retain names, classification references, territories, authorities, legal systems, scopes, relationships, external identifiers, recognition claims, effective validity, status, provenance and extensions; no field may be silently discarded during migration.

### Provider qualification and freeze handoff
Existing G3 anchors FC-199 and FC-205 to FC-135 (candidate leaf FC-053), and FC-206 to FC-142 (candidate leaf FC-079 with FC-076) remain open. Require exact facade export, feature-qualified compile evidence and positive/negative semantic tests before admission. WorkBudget is the existing FC-102 candidate, not a new type. Shared classification, standards, localization and Wire semantics are ownership boundaries, not automatic imports. Preserve all 126 routes and 487 contracts.

Design review must check the recovered leaf inventory against the final file contracts, confirm exact qualified types and error envelope, approve physical reference package paths and schema, and obtain independent approval. Actual dataset rights and coverage are separate evidence requirements; unknown rights block distribution. This crosswalk covers all groups in the retained recovery digests, not a proven verbatim exhaustive original leaf audit. No Rust tests or compilation executed; no D4 or freeze claim. No Accounting or Ledger Core changes.


## B287 — Normative design closure candidate and compatibility alignment

### Precedence and retained interfaces
The collective contract register remains the controlling candidate baseline. Earlier recovery examples and B283–286 signatures are explanatory or additive candidates, not replacements. The following seven signatures are reproduced from the existing collective register; all remain subject to G3 qualification.

| Contract | Existing signature | Qualification |
|---|---|---|
| FC-193 `src/jurisdiction/applicability/context.rs` | `pub fn applicability_candidates(context: &ApplicabilityContext, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<ApplicabilityCandidates, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-195 `src/jurisdiction/authority/instruments.rs` | `pub fn resolve_instrument(id: &InstrumentId, cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot) -> Result<AuthorityInstrument, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-197 `src/jurisdiction/compatibility/mapping.rs` | `pub fn map_legacy_jurisdiction(code: &str, snapshot: &JurisdictionSnapshot) -> Result<MappingEvidence, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-199 `src/jurisdiction/identity/authority.rs` | `pub fn resolve_authority(id: &AuthorityId, snapshot: &JurisdictionSnapshot) -> Result<AuthorityIdentity, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-203 `src/jurisdiction/registry/validation.rs` | `pub fn validate_registry(snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<(), JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-205 `src/jurisdiction/territory/relationships.rs` | `pub fn territorial_relationships(id: &TerritoryId, cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<Vec<TerritorialRelationship>, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |
| FC-206 `src/jurisdiction/validity/bitemporal.rs` | `pub fn select_claims(cutoff: &ReferenceCutoff, snapshot: &JurisdictionSnapshot, budget: &mut WorkBudget) -> Result<ClaimSelection, JurisdictionError>;` | Candidate tokens indexed; provider and compilation pending |

### Reconcile terminology without breaking contracts
- FC-203 owns JurisdictionSnapshot. RegistrySnapshot in earlier Jurisdiction examples denotes that same specialist snapshot, not a second concrete type; a generic registry snapshot abstraction, if needed, requires separate collective approval. RegistryCandidate is unvalidated input and must not be accepted as a validated snapshot.
- ReferenceCutoff remains the existing shared candidate used by FC-195/205/206. TemporalQuery in earlier examples denotes the jurisdiction query semantics (effective instant and recorded cutoff); if extra query fields are required, compose the cutoff rather than duplicate its representation. Do not claim an exact alias until the shared cutoff provider is qualified.
- WorkBudget remains FC-102; ResourceBudget is superseded terminology. Charge before expensive work; cancellation, exhaustion and malformed evidence are typed failures, not empty successful results.
- Existing InstrumentId in FC-195 is retained pending qualification of its jurisdiction-specific meaning; do not substitute a financial instrument identifier. AuthorityInstrument is legal/authority evidence, not a financial payoff contract.
- Existing unbudgeted signatures must not be silently replaced. Their implementation must use bounded lookup on a validated snapshot or return explicit failure; any variable-work traversal requiring caller budget needs an additive qualified interface or approved signature change. Do not hide unbounded scans behind convenience methods.
- FC-197 legacy mapping preserves original input and reports ambiguity; the richer alias query is an additive candidate, not a replacement. FC-193 candidate enumeration is not a final legal determination. FC-206 claim selection must never leak later recorded knowledge.
- JurisdictionError is one specialist error envelope with typed shared causes; its exact shared error binding remains collective work. PB-036/037/038 are identifier/temporal routes, not error-provider routes (corrects earlier wording).

### Qualification and physical placement decision
Retain root Common package and the 15 existing canonical Rust paths as the design baseline; no additional Rust or data path is admitted. Reference package placement is deliberately a collective reference-data decision, not a specialist-specific hardcoded directory. FC-203 accepts immutable validated reference records independent of physical location. Package schema, rights and authenticated distribution must be qualified before any production dataset is activated. Unknown rights block redistribution, not design review. No source-specific legal assertion is invented to fill missing data.

### Design review exit versus implementation admission
The specialist consolidation is ready for collective design review, not frozen or certified. Reviewers must approve the above precedence, the exact shared cutoff/error/identity providers, physical data package ownership and schema, and any additive interface candidates. Preserve PB-036 (FC-199 to FC-135), PB-037 (FC-205 to FC-135), PB-038 (FC-206 to FC-142) as open; no new route is created. Verify facade exports, feature compatibility, compilation and semantic tests at implementation qualification. Actual dataset coverage, licensing, benchmark results and D4 are implementation evidence, not fabricated design completion. All 35 original acceptance requirements remain traceable. The retained recovery inventory is not a verbatim exhaustive leaf audit.

### Handoff
Stop repeated Jurisdiction-only recovery passes. Carry unresolved collective decisions into the shared freeze review; next specialist Classification starts from its existing ZIP specifications and consults the repository only to confirm missing features. No Accounting or Ledger Core change; no Rust implementation or admission.
