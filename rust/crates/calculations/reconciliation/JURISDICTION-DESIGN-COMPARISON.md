# Jurisdiction design comparison — Revision 20

Source: rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Retrieved 103860 characters; 62 numbered sections. Capability comparison based on section headings and explicit ownership statements, particularly §6.1, §29.2, §31, §36 and §53. Not file-level equivalence.


## Revision 20 — controlling jurisdiction boundary

Common Jurisdiction owns jurisdiction identities, relationships, historical definitions, scope matching and authority references. Taxation owns tax rates, residency and tax calculations; Accounting owns framework selection and recognition; Compliance owns regulatory evaluation. Calculations may only consume validated, versioned mathematical parameters. Reject missing or ambiguous required parameters; never substitute country defaults. Earlier conflicting paths remain migration inventory, not implementation authority. No deletion before equivalence verification.

## Package dispositions
- `tax/`: Taxation owns tax rates, residency and tax calculations; migrate competing rules only after equivalence.
- `tax_reporting/`: Consume authoritative tax results and jurisdiction metadata; no local applicability engine.
- `ifrs/`: Accounting owns framework selection and recognition.
- `equity_payroll/`: Consume validated statutory parameters from responsible domains.
- `group_accounting/`: Consume resolved cross-jurisdictional context; Accounting owns treatment.
- `treasury_fx/`: Consume canonical monetary jurisdiction and currency metadata.
- `assurance/`: Compliance owns regulatory evaluation; no competing rules.
- `advisory/`: Do not determine legal applicability.
- `reporting/`: Consume authoritative jurisdiction metadata without interpreting legislation.

## Verification gates
- Identical validated parameters yield identical mathematical results regardless of locale or jurisdiction label.
- Missing or ambiguous required parameters fail explicitly; no implicit tax rate or country fallback.
- Historical replay preserves parameter versions and provenance.
- Cross-jurisdiction context is resolved by the authoritative owner, not inferred from currency or language.
- OVL-061, OVL-062, OVL-116, OVL-154 and OVL-210 remain open pending individual equivalence review.
- Common and Ledger Core remain unchanged; no source edits or package deletion authorised.


## Revision 21 controlling market-data boundary

Market Data controls observation identity, source resolution, freshness, historical vintages, corrections, provenance, missing-data policies and snapshots. Financial Mathematics owns reusable financial algorithms; Statistics owns generic statistical methods; Valuation owns measurement models; Risk owns VaR, expected shortfall, stress, scenario and exposure assessment; Accounting owns recognition. Calculations must not duplicate these responsibilities. Inputs must identify immutable observation versions, effective and knowledge times, currency/unit, quality and provenance as applicable. Missing or stale data must be explicitly resolved by the authoritative owner, never silently fabricated. No local fallback if a canonical API is unavailable. Earlier conflicting paths are migration inventory only; preserve functionality until equivalence is demonstrated.

Apply the boundary to any market-dependent proposed function; otherwise no new market-data dependency is required.


## Revision 22 — controlling Standards boundary

Common Standards owns versioned standard identities, normative references, adoption and generic applicability metadata. Accounting owns recognition, framework selection and measurement policy; Taxation owns statutory interpretation; Compliance and Audit own assessment; Reporting owns report construction and XBRL semantics. Pure numerical algorithms delegate to the canonical Common mathematical foundations. Section 4.1 of the Standards design references existing IFRS calculation components; treat this as a migration inventory, not proof of exclusive mathematical ownership. Do not delete or relocate functionality until equivalent canonical APIs, policy inputs and regression evidence exist. Missing standard edition or required policy inputs must fail explicitly. Preserve standard edition, requirement reference and effective-date provenance where applicable; do not embed a competing standards registry or policy engine. Common remains unchanged.


## Revision 23 — controlling Units boundary

Common Units owns quantity types, dimensions, conversion, measurement uncertainty representation and packaging definitions. Consume canonical quantities and conversion evidence; reject incompatible dimensions, missing context and unsupported conversions. Preserve precision and uncertainty; never impose a universal decimal scale or silently strip dimensions. Money remains authoritative for monetary arithmetic. No duplicate unit registry or conversion engine. Equivalent-unit costing is explicitly excluded from Units; its final ownership requires comparison with Costing and Financial Mathematics before retention or migration. Missing canonical APIs block migration; no local fallback. Earlier conflicting proposals are migration inventories, not implementation authority.


## Revision 24 — controlling Common Master boundary

Baseline: Common master design at ba0466dca2a0e33d60f482d6bab25210bc2128e7, sections 3, 6–7, 13, 15–31, 32–37, 43–52. Common owns shared primitives and reusable specialist mathematics. The master recognises business-specific calculation orchestration in Calculations and Application; under the owner's stricter pure-calculation mandate, only deterministic numerical composition is eligible here, with workflow orchestration outside this crate. No duplicate algorithm, numeric type, Money, allocation engine, registry, policy engine or ledger authority. Six-decimal journal representation is not an internal precision ceiling. Approximation must not silently become authoritative Money. Dates and policy parameters are explicit inputs. Missing canonical APIs block migration; no local fallback. Earlier trees remain migration inventories, not implementation authority. Retention requires documented unique mathematical semantics, canonical dependency, equivalence tests and owner approval before removal. All 17 Common designs retrieved; capability-level evidence only, not exhaustive file equivalence. OVL-058, OVL-116, OVL-210 remain open.
