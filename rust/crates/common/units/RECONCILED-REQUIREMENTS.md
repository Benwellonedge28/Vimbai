> **Second half of the design, not a rival to it.** [UNITS-DESIGN.md](RECONCILED-REQUIREMENTS.md) governs the scope, file paths and module layout. This file adds the reconciled requirements, interfaces and acceptance cases. Any "authoritative", "replacement" or "candidate" wording below describes an earlier proposal. Paths beginning `common/rust/crates/common/` were moved; see [where each file went](../docs/MOVED-FILES.md).

# Units — authoritative consolidated design (B391)

## Controlling interpretation
Design consolidation only. Source confirmation at 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 9d90742eb0d3b764136a062c43311490ec6462e2, 98095 characters, 52 sections, as recorded in the retained recovery evidence. This is not verbatim original recovery. The canonical FC/OVL/CO/DA registers and approved governance control conflicting historical proposals. ADR-003/R1 retain the root-internal default; no independent package, new file candidate or dependency edge is admitted. Earlier pending original-inspection statements are historical; the seven recovery digests record subsequent completion. All implementation gates and prerequisite routes remain open. Consumer migration is external to independent provider qualification. No hardcoded consumer identity, registration, book type or reverse dependency.

## Functional contract
Units owns stable unit identities and immutable definition revisions, dimension vectors and semantic quantity kinds, exact quantities, measurement systems, conversion evidence, uncertainty representation and registry validation. Use shared numerical primitives, never a competing Money or solver. Addition requires both dimension and kind compatibility. Checked exponents and canonical ordering are mandatory. Linear factors are exact nonzero rationals; affine absolute values use offsets, differences do not. Nonlinear methods require explicit domains and error bounds; contextual conversion requires applicable evidence and revision. Conflicting paths fail rather than select first match. No default density, package contents or ambiguous symbol resolution. Product-specific packaging, commodity grade, inventory movement, financial recognition and recording are external. Preserve original values, uncertainty, historical editions and explicit quantisation. No silent float-to-exact reconstruction. Immutable supplied snapshots, no network fallback, no arbitrary permanent unit-count cap; configurable work budgets and typed failure. Trust, distribution and durable activation are external. Generic independent fixtures qualify the provider; consumer migration does not gate independent qualification. Preserve all 35 original acceptance criteria (29 independent, 6 external/system), 12 invariants, 21 suites, 41 error concepts and 23 roadmap phases as recorded below. These are design requirements, not passes.

## Consolidated evidence and traceability
The following retained documents are incorporated with their historical status labels intact. They are subordinate to the controlling interpretation above; no old proposal becomes an approval by inclusion.

---

## Retained evidence: `common/rust/crates/common/assurance/UNITS-ORIGINAL-CLOSURE-REVIEW.md`

SHA-256: `6c1952fdc25c429a317707302fc42426388303c37996f2efd293dc937b94ebb8`

# Batch 78 — Units original-design closure review

Proposed dispositions only. Repository original `rust/crates/common/units/UNITS-DESIGN.md`, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 9d90742eb0d3b764136a062c43311490ec6462e2. Retrieved original; reviewed opening 11,000 characters and complete heading inventory. Prior Batch 43 records 98,095 characters. Consumer source examples below are claims in the original, not freshly inspected consumer code. No approved package allocation.

## Original section mapping
| Sections | Disposition and qualification |
|---|---|
| 1–7 | Preserve universal systems and standards; proposed independent package remains subject to ADR-003 and collective dependency approval. |
| 8–12 | Stable unit identity and immutable definition revision; canonical dimension vector plus semantic kind; exact integer/rational/decimal primitives shared, never Money as Quantity. |
| 13–16 | Linear and affine exact transforms; nonlinear models require bounded error and domain; contextual transforms require explicit evidence; graph paths must agree or fail. |
| 17–24 | Units owns packaging measurement semantics; Catalogue owns product-specific package definitions; commodity density and quality are evidence, not universal constants. Energy, labour, digital and environmental quantities use typed dimensions. |
| 25–30 | Preserve uncertainty separately from value, explicit quantization, historical/custom definitions and ambiguity-aware parsing; locale rendering belongs to Internationalisation. |
| 31–36 | Immutable registry snapshot; platform distributes, Security verifies trust, Runtime supplies budgets; no network dependency in conversion. |
| 37–42 | Consumers own inventory, costing, accounting, invoicing, recognition, OCR and intelligence workflows; Ledger Core validates committed evidence without owning measurement. |
| 43–52 | Typed failure, staged migration, independent vectors, benchmarks and governance gates; no D4 promotion. |

## Existing finding dispositions
| Finding | Proposed boundary | Acceptance obligation |
|---|---|---|
| OVL-055 | Units owns dimensions; Commodities owns grade; Catalogue owns product identity. | Mass plus volume fails; product package conversion requires revision and content evidence. |
| OVL-079 | Inventory owns cost layers, Accounting policy, Units quantities, designated calculations cost methods. | Fractional stock and exact money conserved; incompatible units rejected before valuation. |
| OVL-107 | Common validates semantic editions; platform reference data acquires and distributes. | Offline lookup pins original revision; ambiguous or untrusted update cannot activate. |

## Concrete qualification obligations
- Linear scale: 1 m = 100 cm exactly; rational inverse round trip preserves value. Dimension vectors alone cannot equate count, angle and ratio. Reject addition across semantic kinds.
- Affine conversion: 0 °C = 273.15 K for absolute temperature; a 1 °C difference = 1 K difference. Applying offset to a difference is an error.
- Context: 2 L to mass requires density with unit, applicability and revision; at 0.8 kg/L result is 1.6 kg. Missing density fails; no implicit water assumption.
- Nested packaging: 40 cases × 24 bottles × 0.75 L = 720 L only for a declared package revision. Variable contents require measured evidence. Gross minus tare must use compatible units and preserve uncertainty.
- Conversion graph: conflicting exact paths (factor 2 versus 3) fail validation; no first-match selection. Nonlinear inverse outside domain fails; approximate result includes error bound, not an exact label.
- Historical/custom aliases: identical symbol in distinct namespaces is ambiguous without context; historical snapshot remains replayable after update. Reject invalid edition without replacing active snapshot.
- Allocation FC-177: use existing exact allocation kernel after ownership approval; preserve signed quantity and residual. FC-178 namespace only. FC-446–448 specification, independent vectors and tests remain proposed, not executed. No new file candidates or graph edges.
- Migration: original cites f64 inventory quantities and unit costs, equivalent-unit calculations and restricted accounting measure vocabulary. Reinspect actual consumers before replacement; preserve existing APIs until checked typed adapters pass differential tests. Never reconstruct exact historical decimal from binary float without marking provenance.

## Closure gates
Full clause mapping, all 14 candidate file prerequisite bindings, actual consumer inspection, package approval and executable conformance remain pending. Three existing findings receive proposed dispositions, not closure. No source edits or tests.


---

## Retained evidence: `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-01.md`

SHA-256: `e92f701d35470c56e5830832b248cdcec20a40dcf11c9813c4e3e7f1b1232f7b`

# Units original recovery 01 — B261
Source: rust/crates/common/units/UNITS-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 9d90742eb0d3b764136a062c43311490ec6462e2; characters 1–9000 of 98095. Next offset 9001. Semantic digest.

Units owns quantities, physical dimensions, measurement systems, unit conversions and reference data across international, national, regional, historical, traditional, scientific, industrial, commercial and custom systems. Exactness where mathematically possible, dimensional correctness, historical preservation, offline operation, sovereignty, determinism, extensibility and internationalisation. Original vimbai_units package proposal not approved. Historical inspection at ec73d6eff45b849333c6e1501a3b381b6d2f7661 reported f64 inventory quantities/unit costs, f64 equivalent units/completion factors, accounting vocabulary money/percent/count, numeric rounding helpers and Money aggregation in invoices. These are historical design evidence, not fresh source verification. Inventory valuation and costing algorithms stay with owners. Ledger Core untouched. Generic quantity contracts must not hardcode consumers. Proposed examples: kg + g exact conversion; kg + litre rejected absent explicit contextual relationship; box-to-item requires packaging evidence; unknown unit explicit; historical revision pinned; Money delegated. No new dependencies or implementation admission. Original governance requires approved work claim and comprehensive discovery; final signatures and file ownership pending.


---

## Retained evidence: `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-02.md`

SHA-256: `6ce912f407467a559fac75242bb67424a1114c66eef050d858b20e3006323c78`

# Units original recovery 02 — Batch 262
Source: rust/crates/common/units/UNITS-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 9d90742eb0d3b764136a062c43311490ec6462e2; characters 9001–24000 of 98095. Semantic digest, not verbatim recovery.

Units owns unit identity, definitions, dimensions, quantities, measurement systems, dimensional analysis, conversion, uncertainty representation and packaging measurement definitions. Excludes inventory, costing, accounting, ledger, currency exchange, statistics engines, scientific simulation, sensor drivers, persistence and sync. Seven SI bases and all 24 prefixes are versioned scientific definitions. Support derived and compound units, SI, metric, imperial, US customary, troy, avoirdupois, apothecaries, CGS, atomic, natural, astronomical, nautical, traditional regional, industry, organizational, historical and future systems. Traditional units retain geographical, cultural, historical and commodity context. Physical dimension alone does not imply semantic compatibility: shares and livestock are distinct counts.

Proposed ownership: identity/ owns unit, definition, dimension, quantity-kind and system identities; definition/ owns aliases, versions, effective periods; dimensions/ owns vectors, bases, exponents, equations, physical and semantic compatibility; quantities/ owns measured, estimated, exact, discrete, continuous, signed, nonnegative, range and interval semantics; quantities/arithmetic/ delegates numeric operations to root while enforcing dimensional constraints. numeric/ exact_value, decimal_reference, rational_reference, symbolic_factor, approximate_value, numeric_policy, representability and checked_operations must reuse root numeric authority; symbolic conversion semantics remain Units-specific. systems/ owns versioned measurement definitions and mappings including traditional contextual definitions. Avoid duplicate quantity_kind authority between dimensions/semantic and quantities/. No independent package or new graph edge admitted.

Candidate conformance: 1 kg + 500 g = 1.5 kg exactly; kg plus litre rejected; mass-volume conversion requires explicit applicable contextual evidence; shares and livestock counts incompatible; torque and energy distinguish quantity kinds; US and imperial gallons distinct; packaging conversion requires scoped relationship. Proposed cases, not executed tests. Consumer-specific migrations remain external. Preserve canonical contracts and routes; Accounting and Ledger Core untouched; all seven implementation gates open. Next offset 24001.


---

## Retained evidence: `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-03.md`

SHA-256: `9e2d6c6b15e9a2b8dc4c7e71d5de7492df0bae576d4fc1c8b32c808c393133d2`

# Units original recovery 03 — Batch 263

Source: rust/crates/common/units/UNITS-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 9d90742eb0d3b764136a062c43311490ec6462e2. Inspected characters 24001–39000 of 98095. Next offset 39001. Semantic digest, not verbatim recovery.

## Recovered architecture
Categories: mechanical, thermal, energy, electrical, chemical, optical, radiation, acoustic, temporal, angular, digital, commercial, labour, transport, environmental, financial. These describe measurement kinds, not business engines. Prefixes include decimal and binary. Derived expressions support product, quotient, power, simplification, canonicalization and equivalence. Conversion includes linear scale, affine scale-offset (absolute versus interval), nonlinear transformations with domains, contextual parameters (density, packaging, calendar, commodity), graph path/cycle consistency and ambiguity, evidence traces and reproducibility. Packaging supports fixed, variable, nested and mixed content, gross/net/tare and supplied product references. No universal carton or pallet factor.

## Proposed reconciliation (not approved)
Ratios and precision delegate generic arithmetic, rounding and quantization to root Common. Uncertainty owns measurement representation and delegates statistical algorithms. Measurement owns values, methods, conditions and calibration references, not sensor acquisition. Standards mappings reuse Standards identity; geography reuses Jurisdiction; localisation and formatting reuse Internationalisation and root numeric formatting. Integrity delegates cryptographic primitives; updates validate immutable candidate changes, not storage or network orchestration. Registry supports indexes, snapshots, federation and overlays. Parsing has explicit resource budgets; discovery and validation preserve ambiguity. Provenance retains licensing and conversion evidence. Interoperability owns reference schemas, not transport.

Consumer-specific legacy_inventory_quantity.rs, legacy_accounting_measure.rs, legacy_invoice_quantity.rs and legacy_costing_quantity.rs are migration evidence, not Common module admissions. Generic legacy numeric and unit-string mappings and compatibility reports remain candidates. No consumer registration or reverse dependency.

Data: standards (SI, ISO/IEC 80000, UCUM, UNECE Rec20/21, QUDT, OM), systems, geographical references, dimensions, quantity kinds, prefixes, conversion definitions, packaging templates, historical, localisation, schemas, snapshots, manifests and licenses. One canonical definition, indexes reference it. Data-driven units; no Rust file per individual unit. Original tests cover identity, dimensions, quantities, systems, prefixes, standards, derived units, four conversion kinds, graph, packaging, ratios, precision, uncertainty, parsing, formatting, custom, historical, localisation, registry, provenance, integrity, updates, recovery, compatibility, interoperability, concurrency, property, fuzz, offline, scale and integration. Benchmarks: lookup, arithmetic, dimensional analysis, conversion, parsing, registry loading and concurrent readers.

Proposed conformance: 1 pallet with 10 cartons of 12 items gives 120 items under supplied definition; missing context is not a default factor. Absolute affine values and intervals must remain distinct. Conflicting paths must not silently select a factor. No tests executed. No new graph edges or canonical contract changes. All seven gates remain open; Accounting and Ledger Core untouched. Physical ownership, signatures and approval outstanding.


---

## Retained evidence: `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-04.md`

SHA-256: `9f6dcde25c808e5c6e680546f42ae9f7c8f48735f74dc7f840163ae0e173a41d`

# Units original recovery 04 — B264

Source: rust/crates/common/units/UNITS-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 9d90742eb0d3b764136a062c43311490ec6462e2. Inspected characters 39001–54000 of 98095; next 54001. Semantic digest, not verbatim recovery.

## Recovered contracts
- Standards: BIPM SI, ISO 80000, IEC 80000, UCUM, UNECE Rec20/21, QUDT, OM, OIML, JCGM VIM/GUM, CLDR, IEC binary prefixes and national metrology. Preserve editions, licensing, provenance and effective dates; map external identifiers to one canonical definition.
- UnitId, UnitDefinitionId, DimensionId, QuantityKindId, MeasurementSystemId, ConversionRuleId and RegistrySnapshotId are distinct. Extensible namespaces; gal ambiguous absent context.
- Candidate UnitDefinition fields: unit_id, definition_id, names, symbols, aliases, dimension, quantity_kind, systems, identifiers, reference_unit, conversion, precision, prefix_policy, jurisdictions, effective_period, status, provenance, extensions. No balances, prices, ownership or accounting data.
- Candidate Quantity fields: value, unit definition revision, kind, optional precision and uncertainty. Exact integer/decimal/rational, symbolic factors where supported, explicit approximation and intervals. Discrete, continuous, fractional, signed, nonnegative, measured, estimated, nominal, range, uncertain and derived representations. Consumer determines operational admissibility.
- Seven SI basis dimensions, validated rational exponents. Physical dimension equality insufficient: energy/torque, hertz/becquerel, shares/cattle, concentration/profit margin, radians/generic ratios. Shared numerical primitives; no six-decimal measurement limit.
- Linear, affine, nonlinear and contextual conversion. Absolute temperature differs from interval. Nonlinear domains, reference values, inverse and approximation policy explicit. Context includes density/conditions, package contents, work duration, calendar period, gas conditions, instrument lot and energy content. Missing or ambiguous context rejected.
- Exact paths agree; contradictory cycles rejected; deterministic resolution; approximate path policy explicit. Compound units dynamically constructed. Monetary numerator remains Money/Currency, denominator Units.
- Packaging fixed/variable/nested/mixed, actual specifications supplied externally. Barrel may be standard volume, container or historical measure. Gross = net + tare for compatible quantities; no warehouse stock ownership. Agricultural section begins but is incomplete in this segment.

## Proposed reconciliation checks (not executed)
5 kg + 500 g = 5.5 kg; kg + L rejected without contextual conversion; 5 m × 3 m = 15 m²; inch = 127/5000 m; absolute 10 Celsius = 283.15 K, interval 10 Celsius = 10 K. Exact graph path equivalence. No silent density default. No universal bag size. No consumer-specific branches. Final signatures, package placement and precedence pending; no new FC contracts or dependency edges; all seven gates open. Accounting and Ledger Core unchanged.


---

## Retained evidence: `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-05.md`

SHA-256: `6eab5c5b07ab486d0a454770c14613948f3ddfe3a43fcfd2e0959d4fbd5e97d5`

# Units original recovery 05 — Batch 265

Source: rust/crates/common/units/UNITS-DESIGN.md; commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7; blob 9d90742eb0d3b764136a062c43311490ec6462e2; characters 54001–69000 of 98095. Semantic digest, not verbatim recovery.

## Recovered requirements
Agriculture: local bags, yield, irrigation, livestock and labour; mining: troy versus avoirdupois, carat, grades and standard-condition gas volumes. Commodity identities, grade and prices remain external. Energy and power distinct; kWh = 3600000 J; Ah to Wh requires voltage or more detailed conditions. Decimal and binary information prefixes distinct; byte = 8 bits, kB = 1000 bytes, KiB = 1024 bytes. Person-day requires supplied work-duration convention. Financial quantities include fractional shares, bonds, contracts, fund units, tokens and lots; instrument terms and holdings remain external. CO2 mass differs from CO2 equivalent; GWP factors, horizons and methodology supplied externally. No utility billing, payroll, cloud management or environmental accounting.

Measurement metadata: resolution, precision, significant figures, standard and expanded uncertainty, tolerance, calibration, method and quality. Accuracy not implied by decimal digits. Preserve uncertainty interpretation; deterministic propagation contracts do not duplicate general statistics. Seven rounding modes plus significant figures, measurement increment and exact-only; delegate shared arithmetic, retain original quantity and conversion evidence. Historical units preserve region, dates, source and uncertainty. Custom units namespaced, validated, versioned; no override of authoritative units or arbitrary embedded code. Parsing supports prefixes, aliases, compound expressions, exponents and localization; mW differs from MW; ambiguous symbols require context; explicit resource budgets. Localized display does not alter canonical storage.

Registry layers: baseline, international, national, regional, historical, industry, organisation, local, federated. Canonical records referenced, not duplicated. Immutable snapshots and original definition revisions preserved. Original UnitRegistry methods: resolve(&UnitQuery)->Result<UnitResolution,UnitError>; definition(&UnitDefinitionId)->Result<UnitDefinitionRef,UnitError>; compatible_units(&CompatibilityQuery)->Result<UnitSearchResult,UnitError>; snapshot_id()->&RegistrySnapshotId (all take &self). Original ConversionRequest fields quantity: Quantity, target: UnitDefinitionId, context: ConversionContext, policy: ConversionPolicy. ConversionResult fields quantity: Quantity, exactness: ConversionExactness, evidence: ConversionEvidence, registry_snapshot: RegistrySnapshotId. Evidence includes original quantity, source/target/rule revisions, context, precision policy and snapshot. Offline core, local imports and available trust material; external acquisition and distribution delegated.

## Proposed reconciliation
Exactness, contextual dependency, rounding and measurement uncertainty are orthogonal; contextual conversions can be exact. Final types and resource contracts require collective approval. No consumer-specific registration, no new dependency edges, no modifications to Accounting or Ledger Core. Preserve all canonical contracts and seven open gates. Next offset 69001. No Rust tests executed.


---

## Retained evidence: `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-06.md`

SHA-256: `05583754ef2e4719920abd81a66410d900880a529fc7f6c6c6f6bd54a9595cd4`

# Units original recovery 06 — Batch 266

Source: rust/crates/common/units/UNITS-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 9d90742eb0d3b764136a062c43311490ec6462e2. Characters 69001–84000 of 98095. Semantic digest, not verbatim recovery.

## Recovered requirements
- Authorized definitions, provenance/licensing, versioned parsing, identity/dimension validation, factor/graph consistency, ambiguity detection, immutable candidate, integrity/compatibility checks, atomic activation via storage, historical retention. Failure leaves active snapshot intact. Crypto, persistent transactions and distribution external.
- Threats: factor manipulation, identity substitution, historical replacement, malicious expressions, overflow, excessive precision, inconsistent cycles, namespace contamination, ambiguous symbols, downgrade, forged standards, malicious custom units, context substitution, unauthorized changes. Immutable authenticated definitions, checked arithmetic, explicit resolution, schema validation, verified context, external access control. Forbid unsafe Rust and arbitrary executable conversion scripts.
- Indexed identity, aliases, dimensions and temporal lookup; deterministic conversion; streaming/pagination; immutable concurrent readers; atomic activation; resource-aware loading and arbitrary precision; explicit expression budgets, no arbitrary unit/dimension/registry counts.
- Historical integration examples: inventory typed Quantity and proposed MonetaryRate; inventory valuation external; costing and equivalent-unit calculations external; accounting measures and invoicing external; Currency owns monetary identity, FX external; instrument-specific lots and multipliers external. Two tonnes = 2000 kg; at USD 0.30/kg = USD 600; illustrative balanced journal, not executed. Physical quantities never added to monetary balances. Continuous processing does not require closing periods; Units owns no accounting schedule.
- Intelligence interprets anomalies; Units supplies validation evidence. OCR extracts expressions; extraction confidence distinct from measurement uncertainty. Book examples are illustrative; recognition independent of monetization.
- Original 41 errors cover identity, definition, dimension, kind, expression/prefix/exponent, conversion domain/context/factor/cycle/path, division by zero, exact representability, precision/rounding, uncertainty, packaging/cycles, snapshots, schemas/extensions, trust/integrity/signatures, updates, budgets and compatibility. Typed deterministic localizable errors; never silently zero.
- Original M1–M23 migration covers discovery, consumer audit, fixtures, identities, dimensions, numeric reconciliation, registry, linear/affine/nonlinear/contextual conversion, packaging, historical/custom, compatibility, consumer migration, ledger compatibility, duplicate removal and independent verification. Legacy missing units remain unresolved or explicitly legacy-unitless, never invented.

## Proposed reconciliation (not approved)
Generic resource contracts for input size, parsing depth, magnitude, graph work, memory and cancellation; reuse shared arithmetic and errors. Separate extraction confidence, semantic ambiguity, measurement uncertainty, approximation and rounding. Consumer migration remains external; no consumer registrations or reverse dependencies. Common readiness independent of consumer rollout. Preserve all canonical contracts and existing dependency graph; no source modifications or executed Rust tests. Accounting and Ledger Core untouched. All seven implementation gates open.

Next offset 84001. Final signatures, physical ownership, precedence and approval pending.


---

## Retained evidence: `common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-07.md`

SHA-256: `1c7d620d46ef440ad5170b2b6603e9afb6efb09474a520c735abb65275386ea5`

# Units original recovery 07 — Batch 267
Source: rust/crates/common/units/UNITS-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 9d90742eb0d3b764136a062c43311490ec6462e2. Characters 84001–98095; complete inspection of 98095 characters, 52 sections. Semantic digest, not verbatim recovery.

## Invariants (proposed trace labels UNT-I01–12)
Canonical identity; dimensional compatibility; semantic quantity-kind compatibility; exact mathematical equality; exact invertible round trips; historical revision preservation; mandatory context; registry consistency; no silent precision loss; no arbitrary executable definitions; private namespace isolation; deterministic results for equivalent inputs and snapshots. Identity must distinguish stable unit identity from immutable definition revision.

## Verification
21 suites: SI, international standards, dimensions, quantities, linear, affine, nonlinear, contextual, packaging, historical, precision, uncertainty, parsing, security, concurrency, recovery, offline, property, fuzz, scale, integration. Generic fixtures support independent conformance. Targets: 100% SI base units, prefixes, approved standards, approved categories, historical revision preservation; zero silent incompatible conversions, silent precision loss, duplicate canonical identities, unresolved activated authoritative conflicts, unsafe owned Rust, duplicated Ledger Core or Money, arbitrary unit-count limits. Coverage scoped to approved documented sources, not undocumented units. No tests executed.

## Performance and file contracts
Representative mobile, PC, small business, enterprise, manufacturing, mining, government and distributed profiles. Report hardware, memory, dataset size, numeric complexity, concurrency and elapsed time; no unsupported throughput claims. Each admitted file: PURPOSE, STATUS, SCOPE, NON_SCOPE, PUBLIC_CONTRACTS, DEPENDENCIES, INVARIANTS, DATA_MODEL, ERROR_SEMANTICS, SECURITY, CONCURRENCY, RESOURCE_MANAGEMENT, COMPATIBILITY, VERIFICATION, ACCEPTANCE_CRITERIA, FREEZE_CRITERIA. No placeholders or fabricated factors.

## Original 35 acceptance criteria, proposed grouping
Independent (29): repository/governance reconciliation; canonical identities; seven SI base units; all prefixes; international standards; global/historical systems; exact quantities; dimensional analysis; semantic compatibility; linear; affine; supported nonlinear; contextual; compound units; nested packaging; uncertainty; explicit precision/rounding; custom systems; localized names/symbols; immutable historical definitions; authenticated updates; offline; organization isolation; resource-aware execution; Currency/Money separation; Ledger Core non-duplication; legacy compatibility; file documentation; independent readiness verification.
External/system (6): Inventory, Costing, Accounting, Invoicing, Financial Instruments integration; workspace/integration tests. Independent Common tests still mandatory. Original checklist 0/35, not implementation evidence. D4 requires ownership, acyclic dependencies, schemas, numeric/measurement/conversion/registry/security/data governance/migration contracts, verification and per-file specifications.

## Disposition
Units owns physical/commercial quantity semantics, not monetary amounts, instrument terms, business activity, recognition or journal integrity. Original separate vimbai_units package and workspace registration remain proposals under ADR-003/R1; no new edges admitted. Preserve existing source until approved migration. Historical source audit was partial; original governance/work claim and file contracts outstanding. Consumer-specific integration remains external. Final signatures, physical ownership, normative precedence and owner approval pending. Preserve all canonical contracts/routes and seven open implementation gates. Next: Calendar original source offset 1.


---

## Retained evidence: `common/rust/crates/common/specifications/units/CONVERSION-EVIDENCE-CONTRACT.md`

SHA-256: `de6b7f0953570a35c50b2c671eaf0d44dde28c2c7d60e003d1fa7b1182540c17`

# Conversion Evidence Contract

Status: proposed supplemental contract, Batch 48. No implementation qualification.

## Evidence
Pinned repository commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`; `rust/crates/common/units/UNITS-DESIGN.md` blob `9d90742eb0d3b764136a062c43311490ec6462e2`. Opening section inspected only; full comparison pending.

## Ownership
Units owns dimensional algebra; commodities owns grades; money owns monetary arithmetic.

## Interface
Input: Quantity, source and target unit IDs, conversion edition, precision policy.
Output: Converted quantity with exactness and conversion evidence.
All reference editions must be explicit and immutable for replay. Use existing candidate modules and shared canonical identifiers; no new Rust file candidates are authorised by this supplement.

## Failure semantics
Reject incompatible dimensions; contextual conversion requires explicit context; no silent rounding. Resource exhaustion returns a typed failure without partial authoritative mutation. Offline execution uses pinned local evidence or returns unavailable. No network fallback inside pure computation.

## Acceptance and migration
Test affine temperature, rational scale, incompatible dimensions, density-dependent conversion and inverse error bounds. Compare legacy consumers before replacing interfaces. Require cross-platform canonical replay, negative tests and independent review. Retain old interfaces until compatibility evidence and migration approval exist.

## Traceability
Supplement to the existing OVL/CO/DA/FC registers and the units reconciliation working document. Individual finding closure is not asserted; exact per-finding mapping remains a review gate.


---

## Retained evidence: `common/rust/crates/common/specifications/units/DIMENSIONAL-ALGEBRA.md`

SHA-256: `91af41e8d3032da0db67a045cd8d7ccfd15935f86071581c84d08ff406646d25`

# Dimensional algebra

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

A unit definition binds stable identity, dimension vector, semantic quantity kind, exact scale, optional affine offset, validity and provenance. Dimension vectors are finite maps of base dimension IDs to checked integer exponents; remove zero exponents and order by stable identity. Multiplication adds exponents, division subtracts them. Addition requires compatible dimension and kind. Dimensionless count, angle and ratio need not be semantically interchangeable.

For linear units with canonical scale s, conversion from A to B is x*sA/sB. For absolute affine values use canonical y=sA*x+oA and target (y-oB)/sB; differences omit offsets. Factors are nonzero exact rationals; physical restrictions on sign are explicit definition rules. Cross-dimension conversion requires contextual evidence, such as density with applicable conditions, validity and provenance. No implicit mass-volume equivalence. Approximate constants must carry explicit error bounds and may not masquerade as exact.

Allocation requires compatible quantities and nonnegative weights with positive total. Use shared exact arithmetic, deterministic tie ordering and explicit quantum if needed; shares plus residual conserve the original quantity. Units owns dimensional validation, not stock movement, monetary valuation or ledger commitment. Do not introduce a second numerical solver or Money representation.

Conformance: metre-centimetre round trip, area exponents, incompatible length/time addition, Celsius absolute and difference conversions, distinct gallon identities, missing density rejection, allocation conservation and checked exponent exhaustion. Historical unit editions must reproduce results offline; malformed or ambiguous definitions fail without defaulting.


## Batch 67 — Reference lifecycle reconciliation

Conversion definitions pin exact factors and edition; incompatible dimensions fail before conversion.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


## Batch 105 — Currency and dimensional semantics

See `common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md`. FC-157–178 individually refined; exact conversion, edition identity, explicit quantum, contextual evidence and shared allocation required. Reference algebra checks passed; no Rust conformance or status promotion.


---

## Retained evidence: `common/rust/crates/common/units/RECONCILIATION-WORKING.md`

SHA-256: `8f97112ba70d3b30e28dedca3b6dcf56cc3fd9de5b47adc1d32b15126981ca3f`

# Units — collective reconciliation working specification

Status: initial boundary supplement, not replacement of the original specialist design. Original specialist Markdown bytes and exact filename are not available in the retained local archives. Preserve and merge them before replacement approval.

## Ownership

Exact quantities, dimensions and conversion. Catalogue product and Inventory stock ownership.

## Ledger integration

| Contract | Component | Master anchors | Invariants | Owner | Ledger responsibility | Boundary and acceptance |
|---|---|---|---|---|---|---|
| XO-46 | Units | OVL-055 | LC-003, LC-018, LC-019 | Own quantity identity, dimensional compatibility and exact conversion. | Validate declared monetary allocation evidence; never sum incompatible quantities as money. | Mass and volume cannot be added without evidenced conversion; allocation residual remains explicit. |

## Acceptance counterexample

Mass and volume cannot be added without an evidenced conversion.

## Collective controlling requirements

- One Common Money representation; arbitrary-precision decimal, exact integers and rationals as appropriate. No floating-point arithmetic in new Common implementations. Approximation requires explicit precision, error bounds and convergence/failure outcomes. No implicit rounding, missing-to-zero conversion or fixed internal monetary scale.
- Historical, current and future currency identities must remain distinct; preserve denomination, validity and provenance. Six-decimal journal interchange remains a separate existing contract pending formal amendment.
- Safe Rust, deterministic offline operation, explicit resource budgets, no arbitrary business caps, no placeholders. No ledger commitment, domain lifecycle, persistence, scheduling or authorization engine in Common.
- ADR-003 and the retained R1 Common dependency restriction control packaging. Specialist directories are proposed semantic components, not approved independent Cargo packages. Prefer root-internal modules until package allocation and dependency rules are explicitly approved. Semantic prerequisites are not Cargo edges.
- Shared primitive algorithms have one owner; specialist model allocation with Calculations requires approval before moving code. Existing interfaces remain until verified consumer migration. Historical evidence is immutable.
- D4 requires executable evidence, not document coverage. No repository rescan or implementation is authorized by this batch.

## Direct master evidence (verbatim retained findings)

### OVL-055 — Commodities and units

- Priority: P2 (provisional).
- Evidence: Common and Catalogue design scope.
- Proposed reconciliation and destination: Commodities reference identity; Units quantities; Catalogue commercial products.
- Design rewrite keys: `common/commodities`, `common/units`, `catalogue`, `inventory`, `costing`.
- Future implementation acceptance: Precise quantities and linked product identities.
- Status: design pending; implementation deferred.


### OVL-079 — Inventory costing methods

- Priority: P0 (provisional).
- Evidence: performance_measures/src/inventory.rs; domains/assets/src/inventory.rs.
- Proposed reconciliation and destination: Inventory cost layers; Units quantities; Accounting framework policy; canonical calculation.
- Design rewrite keys: `inventory`, `assets`, `accounting`, `costing`, `common/units`, `calculations/performance_measures`.
- Future implementation acceptance: Fractional quantities, exact money and framework-permitted methods.
- Status: design pending; implementation deferred.


### OVL-107 — Reference Data semantics

- Priority: P2 (provisional).
- Evidence: platform/reference-data/REFERENCE-DATA-DESIGN.md introduction.
- Proposed reconciliation and destination: Reference Data dataset acquisition/version/distribution; Common semantic authorities.
- Design rewrite keys: `platform/reference-data`, `common/currency`, `common/units`, `common/commodities`, `common/jurisdiction`, `common/calendar`, `common/standards`, `common/classification`, `common/market_data`, `common/internationalisation`.
- Future implementation acceptance: Preserve appropriate design separation; no competing semantic registry.
- Status: design pending; implementation deferred.


## Next qualification

Retrieve original design, reconcile every clause, qualify nested file ownership, dependencies, public types, migration and independent tests. No physical source inventory is approved.


## Batch 2 — foundational responsibility contracts

Proposed semantic module families, not approved physical paths or Cargo packages. Existing specialist designs must be recovered before replacement. Each row requires executable positive, negative and boundary tests.

| ID | Candidate module family | Contract | Acceptance counterexample |
|---|---|---|---|
| UN-01 | `dimensions/algebra` | Canonical dimension vectors with exact integer exponents and semantic quantity kind; distinguish dimensionless ratios from counts and angles. | Mass plus volume refuses. |
| UN-02 | `identity/registry` | Versioned unit identity, symbol aliases, dimension and provenance; no global symbol uniqueness assumption. | Ambiguous symbol requires context. |
| UN-03 | `conversion/linear` | Exact rational scale conversion; compose factors without rounding. | Round trip through rational factors preserves quantity. |
| UN-04 | `conversion/affine` | Distinguish absolute affine values from differences; offset only applies to absolute quantities. | Temperature interval never receives absolute offset. |
| UN-05 | `conversion/contextual` | Require explicit density, time or other contextual evidence for cross-dimension transforms; never infer commodity facts. | Volume-to-mass without density refuses. |
| UN-06 | `quantities/allocation` | Use Common exact numeric and allocation primitives; Units owns dimensional checks, not inventory or monetary posting. | Allocation preserves quantity and unit identity. |


## Batch 2 — cross-component integration controls

- B2-01: Common root owns exact numerical operations and typed errors. Currency, Units and Calendar consume these primitives; no reverse specialist dependency in the root primitive layer. Semantic prerequisites do not approve Cargo edges.
- B2-02: Currency identity and settlement quantum are distinct from Money precision; ledger validates declared currency evidence and journal interchange, Banking approves rates and Accounting determines recognition.
- B2-03: Units supplies dimensional compatibility and conversion evidence; Commodities supplies reference identity, Catalogue commercial products and Inventory stock facts. No implicit conversion of quantity to money.
- B2-04: Calendar supplies versioned dates and day-count fractions; Runtime supplies clocks and scheduling; Accounting owns periods; ledger binds temporal evidence. Financial Mathematics and Actuarial consume declared conventions, never duplicate them.
- B2-05: Market Data owns observation semantics, not approved rates; Valuation consumes versioned currency, quantity and date evidence. No network fetch inside pure calculation.
- B2-06: Internationalisation formats values without changing canonical identity or precision. Jurisdiction and Standards supply versioned reference evidence, not executable accounting policy.
- B2-07: Preserve historical bytes, reject malformed new input, distinguish unknown evidence from zero. All migrations require consumer equivalence and independent verification.
- B2-08: No new ledger amendment identified by these proposed contracts. Existing six-decimal interchange and ADR packaging constraints remain controlling. No source execution or physical module approval.

## Batch 3 — collective reference controls

- B3-01: All four reference components use stable typed identities and immutable edition references. Common root owns generic identifiers, intervals, exact numbers and digest primitives; no duplicate primitive types.
- B3-02: Reference Data acquires, distributes and caches datasets; Common defines their semantic validation. Authenticity and trust decisions remain with authorized external owners. Offline missing or stale evidence is explicit, never fabricated.
- B3-03: Jurisdiction describes authority and adoption evidence; Standards describes framework editions; Taxation, Compliance and Accounting decide applicability and recognition. No statutory defaults or executable policy engine in Common.
- B3-04: Classification maps reference concepts; Accounting owns account classification and chart decisions. A crosswalk is evidence, not an authorization to reclassify committed entries.
- B3-05: Internationalisation is a presentation and explicit input-parsing boundary; canonical serialization and ledger commitment are locale-independent. Currency and Calendar retain semantic authority.
- B3-06: Reference editions may be superseded, never destructively rewritten. Effective time and recorded time remain distinct. Historical lookup requires the originally bound edition or explicit unavailable evidence.
- B3-07: Semantic prerequisites do not approve Cargo dependencies. Root primitives cannot depend on specialist modules; shared reference contracts must not create mutual imports.
- B3-08: All tests below are proposed acceptance obligations, not executed results. No ledger amendment is proposed; XO-48, XO-50, XO-51, XO-59 boundaries must be checked against the retained ledger register. Original specialist documents remain missing; no replacement approval.


## Batch 4 — collective economic semantics controls

- B4-01: Commodity identity, instrument identity, agreement revision and occurrence identity are distinct typed references. Common root owns generic identity primitives; no duplicate Money or Quantity representation.
- B4-02: Commodities owns grades and reference specifications; Catalogue owns commercial products, Inventory owns stock, Logistics owns delivery execution and Costing owns cost assignment.
- B4-03: Financial Instruments owns typed instrument terms; Contracts owns generic agreement terms. Instrument-specific terms reference agreement revisions without duplicating generic obligations or introducing reciprocal dependencies.
- B4-04: Domain Contracts owns lifecycle and enforceability workflows; Investment owns holdings; Accounting owns classification, recognition and measurement policy. Common structural validation is not a business approval.
- B4-05: Economic Events represents occurrences, not transport messages or journal entries. Platform Events owns delivery; Application orchestrates; ledger-core owns operation equivalence and commitment evidence.
- B4-06: Market Data observations and Valuation results reference immutable terms, grade, currency, quantity and calendar editions. No network acquisition, pricing engine or implicit currency conversion in these four components.
- B4-07: Preserve exact decimals and rational quantities, distinguish unknown from zero, retain historical evidence and explicit uncertainty. Six-decimal journal interchange remains a separate existing boundary.
- B4-08: Proposed module families and semantic prerequisites are not approved Cargo edges or physical files. No ledger amendment is identified by this batch; original specialist recovery, indirect master screening and executable qualification remain pending.


## Collective reconciliation — batch 5 mathematical integration

- **MC-25 — Single numerical owner:** Common root owns generic arithmetic and transcendental algorithms; specialists delegate. No competing decimal type.
- **MC-26 — Approximation evidence:** Every approximate result records method/version, input digest, precision, enclosure or justified error estimate, and convergence status. Estimates are not certified bounds.
- **MC-27 — Resource and failure:** Caller supplies resource budget; deterministic work accounting; exhausted budget returns incomplete outcome, never success or zero.
- **MC-28 — Monetary boundary:** Quantise only under explicit policy; preserve currency and residual; existing six-decimal journal interchange remains until approved amendment.
- **MC-29 — Model ownership:** Common owns reusable primitives; Calculations owns approved specialist measurement; domains own facts and decisions; Accounting recognition; ledger-core commitment.
- **MC-30 — Historical reproducibility:** Pin data, assumptions, calendar, method and precision versions; no implicit current time or network; historical evidence remains immutable.
- **MC-31 — Independent tests:** Use exact rational reference cases, independently derived bounds, metamorphic properties and adversarial cases; no float oracle for authoritative results.
- **MC-32 — Dependency qualification:** Semantic order root → Calendar/Statistics/Financial Math → Actuarial; no Cargo edges approved; R1 and ADR-003 remain controlling.

All contracts are proposed design obligations, not executable evidence. Original specialist designs remain unavailable; recover and reconcile before replacement. Remaining 240 indirect master findings are not qualified by this batch.

Consumer boundary: use versioned mathematical results only where applicable; do not implement competing algorithms or infer business authority from a mathematical result. No new dependency is implied.


## Collective reconciliation batch 6 — Market and valuation foundations

### Collective integration controls

- **MC-33 — Observation versus approval:** Market Data records evidence; Banking approves posting rates; Currency converts. Reject market quote substituted for approval.
- **MC-34 — Historical knowledge:** Separate effective and knowledge times; pin editions. Replay must exclude later revisions.
- **MC-35 — Single mathematical engine:** Valuation delegates generic numerical, probability and discount algorithms; no duplicate production pricing model pending ownership approval.
- **MC-36 — Measurement versus recognition:** Valuation returns evidence, Accounting selects recognition and ledger-core validates committed effects. No direct journal writer.
- **MC-37 — Precision and uncertainty:** No floats; distinguish numerical enclosure from model uncertainty; explicit quantisation with refusal on unresolved rounding.
- **MC-38 — Offline evidence:** Pure selection and measurement consume supplied snapshots; Integrations and Reference Data own transport; missing evidence is typed failure.
- **MC-39 — Resource and determinism:** Explicit budgets and stable ordering; exhaustion cannot produce certified result; no hardcoded business capacity.
- **MC-40 — Qualification:** Independent vectors, historical replay and consumer migration required; no implied Cargo package approval or D4 claim.

All module paths below are semantic candidates, not verified physical files. Original specialist designs remain missing; 240 indirect master findings remain pending. No repository rescan, code changes or ledger amendments. XO-52 and XO-53 remain controlling ledger interfaces.

Consumer boundary: preserve supplied observation and valuation evidence references when applicable; do not introduce market ingestion, valuation arithmetic or posting authority into this component. Existing component ownership remains unchanged.


## Collective reconciliation batch 7 — Indirect master findings, tranche 1

40 of 240 indirect findings individually assessed. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-002 — Payroll and HR

- Common interfaces: units, calendar, common.
- Proposed obligation: Represent leave quantities and dated remuneration inputs without implicit unit conversion.
- External ownership and acceptance: HR owns enrolment and leave; Payroll owns valuation; test hours versus days with explicit conversion evidence.
- Original master acceptance: One enrolment and leave authority; monetary payroll consumes verified facts.

#### OVL-005 — Transport and Logistics

- Common interfaces: units, economic_events, common.
- Proposed obligation: Represent distance, duration and trip/consignment references without equating them.
- External ownership and acceptance: Transport and Logistics own distinct lifecycles; test one trip carrying multiple consignments.
- Original master acceptance: No duplicate trip or consignment authority.

#### OVL-006 — Assets inventory

- Common interfaces: units, valuation, common.
- Proposed obligation: Supply exact quantity and measurement inputs, not stock balances.
- External ownership and acceptance: Inventory owns stock; test asset reference cannot create a competing quantity register.
- Original master acceptance: Asset register no longer maintains competing stock balances.

#### OVL-007 — Inventory valuation

- Common interfaces: units, valuation, standards, common.
- Proposed obligation: Supply exact quantities and amounts and versioned measurement evidence.
- External ownership and acceptance: Inventory/Costing/Accounting own layers and policy; test fractional quantity conservation and reject unsupported method.
- Original master acceptance: Exact quantities and amounts; framework-specific methods; reject invalid stock movements.

#### OVL-035 — Department allocation

- Common interfaces: common, units.
- Proposed obligation: Provide exact weighted allocation with validated drivers and conservation.
- External ownership and acceptance: Costing/Accounting/ledger own application and commitment; test zero total driver fails and residual conserved.
- Original master acceptance: Conserve totals, validate drivers, prevent duplicate allocation and require commitment evidence.

#### OVL-039 — Environmental financial boundaries

- Common interfaces: units, common.
- Proposed obligation: Provide exact environmental quantities and monetary representation separately.
- External ownership and acceptance: Environmental/Accounting own facts and recognition; test emissions units cannot be added to money.
- Original master acceptance: No competing recognised balances.


Remaining indirect findings: 200. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 8 — Indirect master findings, tranche 2

80 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-063 — Labour variance

- Common interfaces: units, common.
- Proposed obligation: Supply exact labour quantities and signed differences.
- External ownership and acceptance: Variance owns formula; test hours versus output-scaled standards and component reconciliation.
- Original master acceptance: Explicit sign convention and output-scaled standards; reconcile components.


Remaining indirect findings: 160. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 9 — Indirect master findings, tranche 3

120 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

#### OVL-133 — Operational telemetry target drift

- Common interfaces: common, units.
- Proposed obligation: Represent missing observations separately from measured zero and attach units.
- External ownership and acceptance: Monitoring owns collection; missing sample must not become healthy zero.
- Original master acceptance: Every required deployed process is observed; absent metrics are distinguishable from healthy zero values; no retired service targets or false environment labels.

#### OVL-134 — Dashboard and metric contract reconciliation

- Common interfaces: units, common.
- Proposed obligation: Provide explicit quantity units and stable reference values.
- External ownership and acceptance: Monitoring owns dashboards; reject incompatible unit comparisons.
- Original master acceptance: Dashboards and alerts query emitted metrics with tested units, labels and missing-data semantics; provisioning verifies unique identities.

#### OVL-135 — Memory utilisation alert arithmetic

- Common interfaces: common, units.
- Proposed obligation: Provide exact ratio arithmetic and explicit undefined denominator.
- External ownership and acceptance: Monitoring owns alert policy; test 50/100, 95/100 and absent capacity without floats.
- Original master acceptance: Rule tests demonstrate 50% does not trigger a 90% threshold, 95% does after duration, and missing capacity is not reported as healthy.


Remaining indirect findings: 120. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 10 — Indirect master findings, tranche 4

160 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 80. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 11 — Indirect master findings, tranche 5

200 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 40. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Collective reconciliation batch 12 — Indirect master findings, tranche 6

240 of 240 indirect findings cumulatively assessed; 40 in this tranche. These are proposed consumer contracts, not source verification or new direct rewrite destinations. Original master evidence and acceptance remain controlling pending approval. No repository rescan or ledger amendment.

### Finding-specific dispositions

No additional component-specific obligation identified in this tranche; existing ownership and controls remain in force.

Remaining indirect findings: 0. Original specialist designs still unavailable; replacement approval blocked. All acceptance tests are proposed, not executed.


## Batch 13 — Collective ownership and duplication elimination

Proposed controlling allocation for the retained working designs, not a source-level duplication audit. Consumer names denote semantic use, not Cargo dependencies. Root must not import specialist packages under R1; opaque references or caller-supplied evidence avoid reverse dependencies. Existing APIs and historical requirements remain until migration is verified. No original specialist design is replaced.

| Contract | Authority | Consumers | Responsibility | Nonduplication boundary | Required counterexample |
|---|---|---|---|---|---|
| CO-01 | root | currency units financial_math statistics actuarial valuation | Decimal representation and checked arithmetic | All consume the same decimal/integer/rational primitives; no local decimal wrapper with independent rounding. | Compare exact 0.1 + 0.2 across consumers; reject implicit float conversion. |
| CO-04 | units | commodities financial_instruments valuation | Dimensional algebra and conversion | Commodity quality supplies context; Units owns conversion mathematics; no currency conversion via generic unit factor. | Reject addition of mass and volume without explicit contextual conversion. |
| CO-05 | root | units currency financial_math statistics actuarial valuation | Generic numerical approximation | One numerical algorithm family with precision and error evidence; specialist conventions remain local. | Nonterminating division without precision policy fails. |
| CO-11 | commodities | units market_data valuation | Commodity identity and quality specifications | Units owns conversions; Market Data owns observed prices; inventory owns holdings. | Grade mismatch prevents treating two quotes as interchangeable. |
| CO-20 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding, digest, identifiers and typed errors | Specialists define semantic payloads; root owns generic encoding and digest primitives; ledger owns commitment schema. | Locale change or map insertion order cannot alter canonical bytes; digest alone proves no authorization. |

### Qualification

For each applicable contract, locate existing definitions and consumers before implementation; compare semantics and historical encodings; select one implementation; retain compatibility adapters only when necessary; test the counterexample and consumer equivalence before removing duplicates. Unresolved package placement, original specialist clauses and actual source ownership remain blockers. Six-decimal journal interchange remains unchanged pending formal amendment. No ledger-core, Accounting, Database, Runtime or domain authority is transferred.


## Batch 14 — Semantic duplication and alias disposition register

Each DA entry identifies a potential overlapping responsibility, not a verified existing file or symbol. Destination labels are proposed module families relative to the named owner, not approved physical paths. Preserve all existing contracts, historical bytes and public interfaces until source discovery, equivalence tests and migration approval. Semantic consumption does not authorize Cargo imports; root remains independent of specialists.

| ID | Owner | Consumers | Potential duplicate | Canonical family | Preservation boundary | Acceptance counterexample |
|---|---|---|---|---|---|---|
| DA-02 | root | units statistics actuarial | Decimal wrappers | numeric/decimal | Preserve scale-sensitive encodings separately from numeric equality. | Compare 1.00 and 1 numerically without rewriting historical bytes. |
| DA-03 | root | units calendar financial_math | Fraction implementations | numeric/fractions | Preserve exact numerator and denominator; reject zero denominator. | One third multiplied by three equals one exactly. |
| DA-05 | root | currency units valuation | Residual allocation algorithms | monetary/allocation | Money allocation uses exact totals; Units retains quantity-specific semantics using generic arithmetic. | Allocate negative and positive totals with stable tie ordering. |
| DA-11 | currency | units internationalisation | Denomination rules | denomination/subdivision | Units cannot treat currency as freely convertible dimension. | Nondecimal subdivision preserves exact fraction. |
| DA-12 | units | commodities valuation | Unit conversion tables | conversion/linear | Contextual density and quality evidence remain separate. | Reject mass-to-volume without contextual evidence. |
| DA-13 | units | commodities financial_instruments | Dimensional algebra | dimensions/algebra | Instrument contract multiplier remains instrument term. | Reject incompatible dimensions even with equal numeric value. |
| DA-21 | commodities | market_data valuation units | Commodity grade definitions | grades/specifications | Market observations retain grade reference; Units handles conversion. | Different purity grades cannot be substituted silently. |
| DA-35 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Canonical encoding and digest | encoding/canonical and cryptography/digest | Specialists own schemas; ledger owns commitment schema and history. | Map order and locale do not change canonical bytes. |
| DA-36 | root | currency units calendar jurisdiction classification standards internationalisation commodities financial_instruments contracts economic_events financial_math statistics actuarial market_data valuation | Identifier and error primitives | primitives/identifiers and foundation/errors | Specialists own semantic validation; IDs never prove authority. | Invalid input cannot become default ID or zero. |

### Disposition gates

Record actual definitions, signatures, callers, historical formats and governing ADRs before classifying an overlap as identical, adapter-required, distinct semantics or unresolved. Only identical semantics may share implementation directly. Adapters must preserve errors and historical representation; distinct semantics remain separate. Unknown cases block removal. Test each counterexample, legacy round trips and consumer equivalence before deprecation. No physical alias or deletion is approved by this register. Six-decimal journal interchange remains unchanged; no internal monetary scale cap or floating-point fallback is introduced.


## Batch 15 — candidate physical inventory, tranche 1

Paths below are relative to `rust/crates/common/`. Root-internal specialist modules are a proposed placement under ADR-003/R1, not approved independent packages. Existing design-only directories remain unchanged. Entries are planning candidates, not observed files or implementation authorization. Earlier semantic contracts and DA dispositions control; conflicting candidates require later alias qualification. No original specialist document may be replaced by this supplement.

| Candidate path | Origin and responsibility seed |
|---|---|
| `src/units/conversion/affine.rs` | UN-04 — Distinguish absolute affine values from differences; offset only applies to absolute quantities. |
| `src/units/conversion/contextual.rs` | UN-05 — Require explicit density, time or other contextual evidence for cross-dimension transforms; never infer commodity facts. |
| `src/units/conversion/linear.rs` | UN-03 — Exact rational scale conversion; compose factors without rounding. |
| `src/units/conversion/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/units/dimensions/algebra.rs` | UN-01 — Canonical dimension vectors with exact integer exponents and semantic quantity kind; distinguish dimensionless ratios from counts and angles. |
| `src/units/dimensions/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/units/identity/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/units/identity/registry.rs` | UN-02 — Versioned unit identity, symbol aliases, dimension and provenance; no global symbol uniqueness assumption. |
| `src/units/mod.rs` | Module declaration; no independent semantic implementation. |
| `src/units/quantities/allocation.rs` | UN-06 — Use Common exact numeric and allocation primitives; Units owns dimensional checks, not inventory or monetary posting. |
| `src/units/quantities/mod.rs` | Module declaration; no independent semantic implementation. |
| `test_vectors/units/vectors.json` | Portable versioned input/output and typed failure vectors for specialist contracts. |
| `tests/units/contracts.rs` | Positive, negative and boundary cases for UN-01, UN-02, UN-03, UN-04, UN-05, UN-06. |

All source candidates require specific necessity, visibility, prerequisites and counterexamples before approval. Nested test modules must be wired into the root conformance harness; no empty module or duplicate algorithm is authorized.


## Batch 16 — physical inventory corrections and supporting contracts

This register supersedes candidate paths only, not prior semantic obligations. All paths remain relative to rust/crates/common; no physical files are created or deleted.

| Prior candidate | Canonical candidate | Preservation rule |
|---|---|---|

| New candidate | Required content and acceptance boundary |
|---|---|
| `specifications/units/DIMENSIONAL-ALGEBRA.md` | Specify dimension equality, affine versus linear conversion and exact rational factors. |

All new specifications are planned files, not completed standalone specifications. Nested test paths must be explicitly declared by their harness; root conformance and specialist harnesses must not execute the same cases twice. Bench and example candidates require executable assertions and approved dependency configuration.

### Current canonical candidate paths

- `specifications/units/DIMENSIONAL-ALGEBRA.md`
- `src/units/conversion/affine.rs`
- `src/units/conversion/contextual.rs`
- `src/units/conversion/linear.rs`
- `src/units/conversion/mod.rs`
- `src/units/dimensions/algebra.rs`
- `src/units/dimensions/mod.rs`
- `src/units/identity/mod.rs`
- `src/units/identity/registry.rs`
- `src/units/mod.rs`
- `src/units/quantities/allocation.rs`
- `src/units/quantities/mod.rs`
- `test_vectors/units/vectors.json`
- `tests/units/contracts.rs`


## Batch 21 — individual specialist source contracts

### FC-168 — `src/units/conversion/affine.rs`

- **Responsibility:** Affine absolute quantity conversion
- **Inputs:** Value, source/target unit, exact scale and offset, quantity kind
- **Outputs:** Exact rational result
- **Invariant:** Offset applies only to absolute values
- **Failure:** Incompatible kinds or zero scale
- **Semantic prerequisite:** units/identity/registry.rs; numeric/fractions
- **Acceptance:** 0 Celsius maps to 273.15 kelvin; difference 1 maps to 1

### FC-169 — `src/units/conversion/contextual.rs`

- **Responsibility:** Evidence-dependent cross-dimension conversion
- **Inputs:** Quantity, contextual relation, validity, provenance
- **Outputs:** Exact or bounded result with evidence
- **Invariant:** Never infer density or time from unit symbols
- **Failure:** Missing or expired evidence
- **Semantic prerequisite:** units/dimensions/algebra.rs; numeric/fractions
- **Acceptance:** Litres to kilograms fails without density

### FC-170 — `src/units/conversion/linear.rs`

- **Responsibility:** Exact same-dimension scale conversion
- **Inputs:** Quantity, source and target scale
- **Outputs:** Exact rational quantity
- **Invariant:** Compose scales before rounding
- **Failure:** Zero factor or incompatible kind
- **Semantic prerequisite:** units/identity/registry.rs; numeric/fractions
- **Acceptance:** 1 metre to 100 centimetres and back is exact

### FC-171 — `src/units/conversion/mod.rs`

- **Responsibility:** Declare and curate units/conversion module
- **Inputs:** Qualified child declarations: src/units/conversion/affine.rs, src/units/conversion/contextual.rs, src/units/conversion/linear.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/conversion/affine.rs; src/units/conversion/contextual.rs; src/units/conversion/linear.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-172 — `src/units/dimensions/algebra.rs`

- **Responsibility:** Canonical dimensional algebra
- **Inputs:** Dimension vectors, integer exponents, semantic kind
- **Outputs:** Normalized vector and kind
- **Invariant:** Checked exponents; distinguish count and angle
- **Failure:** Incompatible addition or exponent exhaustion
- **Semantic prerequisite:** numeric/integer; primitives
- **Acceptance:** Length times length gives area; length plus time fails

### FC-173 — `src/units/dimensions/mod.rs`

- **Responsibility:** Declare and curate units/dimensions module
- **Inputs:** Qualified child declarations: src/units/dimensions/algebra.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/dimensions/algebra.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-174 — `src/units/identity/mod.rs`

- **Responsibility:** Declare and curate units/identity module
- **Inputs:** Qualified child declarations: src/units/identity/registry.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/identity/registry.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-175 — `src/units/identity/registry.rs`

- **Responsibility:** Versioned unit identity
- **Inputs:** ID or alias, system, edition, validity
- **Outputs:** Unique unit definition
- **Invariant:** Symbols alone not globally unique
- **Failure:** Ambiguous symbol or conflicting definition
- **Semantic prerequisite:** primitives/identifiers; units/dimensions/algebra.rs
- **Acceptance:** US and imperial gallon resolve separately

### FC-176 — `src/units/mod.rs`

- **Responsibility:** Declare and curate units module
- **Inputs:** Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/conversion/mod.rs; src/units/dimensions/mod.rs; src/units/identity/mod.rs; src/units/quantities/mod.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports

### FC-177 — `src/units/quantities/allocation.rs`

- **Responsibility:** Dimension-aware quantity allocation
- **Inputs:** Quantity, compatible weights, explicit quantum and tie order
- **Outputs:** Shares and residual evidence
- **Invariant:** Delegate exact allocation; conserve quantity
- **Failure:** Invalid weights or incompatible dimensions
- **Semantic prerequisite:** monetary/allocation or shared numeric allocation after qualification; units/dimensions/algebra.rs
- **Acceptance:** Three shares of 1 metre sum to exactly 1 metre

### FC-178 — `src/units/quantities/mod.rs`

- **Responsibility:** Declare and curate units/quantities module
- **Inputs:** Qualified child declarations: src/units/quantities/allocation.rs
- **Outputs:** Reviewed module namespace
- **Invariant:** No independent algorithms or blanket exports
- **Failure:** Missing or duplicate child declaration
- **Semantic prerequisite:** src/units/quantities/allocation.rs
- **Acceptance:** Compile checks resolve each child once and reject private imports


## Batch 26 — Supporting file contracts

### FC-446 — `specifications/units/DIMENSIONAL-ALGEBRA.md`

- **Responsibility:** Maintain normative design for DIMENSIONAL-ALGEBRA.md
- **Inputs:** Controlling Common contracts, retained historical requirements and reviewed amendments
- **Outputs:** Versioned specification with ownership and acceptance boundaries
- **Invariant:** No silent loss of earlier requirements; no implementation claim
- **Failure:** Unresolved conflict or missing original evidence blocks replacement
- **Semantic prerequisite:** Common ownership register; applicable FC contracts
- **Acceptance:** Document exists in archive; SHA-256 verified; normative changes traceable; 1 metre equals 100 centimetres; incompatible dimensions reject

### FC-447 — `test_vectors/units/vectors.json`

- **Responsibility:** Portable independent oracle dataset for units
- **Inputs:** Pinned convention edition, exact inputs and independent expected outcomes
- **Outputs:** Versioned JSON cases with stable IDs and typed expected results
- **Invariant:** No float values for numerical quantities; no self-generated oracle
- **Failure:** Unknown edition, missing expected outcome or digest mismatch
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; test_vectors/manifest.json
- **Acceptance:** 1 metre equals 100 centimetres; incompatible dimensions reject

### FC-448 — `tests/units/contracts.rs`

- **Responsibility:** Execute units positive, negative and boundary contracts
- **Inputs:** Pinned vectors and public qualified interfaces
- **Outputs:** Per-case assertions and explicit failure evidence
- **Invariant:** No skipped required case or duplicate registration
- **Failure:** Mismatch, missing case or unsupported required capability
- **Semantic prerequisite:** conformance/PORTABLE-CONFORMANCE.md; tests/specialists.rs
- **Acceptance:** 1 metre equals 100 centimetres; incompatible dimensions reject


## Batch 27 — Initial requirement traceability

See `assurance/REQUIREMENT-TRACEABILITY.md` in the Common archive root. Component `units` has 14 candidate file contracts in the reverse index. Links are review scopes, not proof of individual requirement satisfaction. Original acceptance and ownership remain controlling.


## Batch 43 — original design evidence

## units

Original: [UNITS-DESIGN.md](https://github.com/Benwellonedge28/Vimbai/blob/a8b5ac33941a5a008718c45c6771f0d78de503d3/rust/crates/common/units/UNITS-DESIGN.md); blob `9d90742eb0d3b764136a062c43311490ec6462e2`; retrieved text length 98095 characters.

Proposed contract: Quantity is not Money. Dimension vectors, exact rational scale and affine offsets; distinguish absolute temperature from differences. Context-dependent packaging and density conversions require explicit evidence. Inventory valuation and costing remain outside Common.

Acceptance vectors (not executed): Reject incompatible dimensions; Celsius/Kelvin absolute and delta; exact rational round trip; package revision; unknown unit; large magnitude and resource exhaustion.

Migration: retain legacy public interfaces as adapters until consumer inventory and conformance pass; do not create a competing authority. Full original requirement mapping and approval remain pending.



## Batch 48 supplement
See `specifications/units/CONVERSION-EVIDENCE-CONTRACT.md` for proposed interface, failure and replay requirements. Units owns dimensional algebra; commodities owns grades; money owns monetary arithmetic.


## Batch 78 — Units closure

Original retrieved at pinned commit; opening and headings reviewed. See assurance/UNITS-ORIGINAL-CLOSURE-REVIEW.md for section mapping, OVL-055/079/107 and concrete conversion obligations. Earlier missing-original status is superseded only for retrieval, not full comparison.

