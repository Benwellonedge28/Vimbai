# Batch 83 — Commodities original closure review

Status: proposed dispositions, not formal closure. Source: rust/crates/common/commodities/COMMODITIES-DESIGN.md at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob bac9922ef3e7a2ba951c4ace305a9728e8c6d32f. Opening sections 1–4 and part of 5 reviewed. Original document cites inventory f64 quantities and prices; consumer source not freshly retrieved in this batch. No claim of full clause coverage.

## Baseline dispositions

- OVL-055: Commodities owns commodity identity, grade and specification; Units owns quantities; Catalogue owns commercial products; Inventory owns stock and Costing owns cost assignment. XO-47 retained. Pending consumer migration and executable verification.
- OVL-107: platform Reference Data owns acquisition, distribution and caching; Commodities owns semantic validation of immutable commodity definitions. Pending registry integration and independent qualification.

## Proposed semantic contracts and acceptance

| Contract | Required behavior | Acceptance vector |
|---|---|---|
| Identity | Stable namespace and revision; labels are aliases | Two grades sharing a name never merge |
| Grade | Typed predicates, methods, tolerances | Missing mandatory assay is unresolved, not pure |
| Quantity basis | Explicit wet/dry/gross/net basis, Units arithmetic | 100 kg wet at 10% moisture by wet mass gives 90 kg dry; missing moisture fails |
| Equivalence | Context-specific criteria and evidence | Same commodity with incompatible grade cannot substitute automatically |
| Origin | Source claims distinct from verified origin | Conflicting origin claims remain explicit |
| Classification | Reference versioned scheme, no duplicate taxonomy engine | Retired code resolves against original edition |
| Quote basis | Bind grade, delivery, unit and currency; Market Data owns observations | Per tonne quote never interpreted as per kg |
| Financial instruments | Reference physical definition, Contracts owns obligations | Futures contract is not inventory stock |
| Registry | Immutable editions and explicit offline availability | Missing historical edition returns unavailable |
| Ledger | Preserve original reference evidence; no journal logic | Grade revision never changes committed transaction |

## Prerequisites and gates

Existing FC identifiers and semantic dependencies remain unchanged. Bind identity, revision, typed quantity, exact arithmetic, provenance, classification and temporal references to approved providers before implementation. Root primitive layer cannot depend on specialists. Original proposed standalone package is not approved under ADR-003/R1; root-internal modules remain preferred pending collective decision. No new Cargo edges or physical file contracts admitted. Verify inventory consumers, quote and valuation integration, historical replay, registry authentication, resource bounds and independent conformance. All acceptance vectors are unexecuted. D4 remains unverified.
