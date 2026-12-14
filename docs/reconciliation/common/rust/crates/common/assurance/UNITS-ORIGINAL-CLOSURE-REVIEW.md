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
