# Batch 44 — Baseline continuity and collective ownership review

Batch 26 and 43 ZIP CRC and complete SHA-256 manifests verified. All 56 original document paths retained. COMMON-DESIGN.md from Batch 26 is an exact byte prefix of Batch 43, preserving all 300 OVL, 20 CO, 36 DA and 487 FC headings/identifiers. This is preservation, not implementation qualification. Other modified baseline documents have not undergone full semantic diff review.

## Repository evidence
Pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Opening sections reviewed; full original requirements comparison pending.

| Original path under rust/crates/common | Blob SHA |
|---|---|
| financial_instruments/FINANCIAL-INSTRUMENTS.md | e72ed406ace20b4fbe4012841a8c694b2fe944f4 |
| commodities/COMMODITIES-DESIGN.md | bac9922ef3e7a2ba951c4ace305a9728e8c6d32f |
| jurisdiction/JURISDICTION-DESIGN.md | 0d6c56d878649ac717061b1866a3c49567cf1ccf |

## Collective dispositions (proposed, no new register IDs)
Financial instruments own instrument identity and typed characteristics; Contracts own generic terms; Financial Mathematics owns evaluation algorithms; Valuation owns measurement methods. A commodity-linked derivative references a commodity definition and a contract, not copied grade or legal metadata. Commodity definitions own grade, origin and physical specifications; Units owns dimensional conversions; Classification owns scheme identifiers and mappings. Jurisdiction owns temporal authority and territorial claims; Standards owns edition and adoption evidence; no legal conclusion or tax decision is inferred from territory alone.

Acceptance: resolve each reference against an explicit immutable snapshot; reject missing or ambiguous references; retain historical versions; prove identical offline replay and absence of dependency cycles. No new candidate paths or finding IDs approved here. Full mapping to existing OVL/CO/DA/FC rows and original design bodies remains pending. No source changes or tests executed.


## Batch 76 closure review
Batch 75 register identifier sets verified; full semantic comparison remains pending. See `assurance/ARCHITECTURAL-CLOSURE-GAP-REASSESSMENT.md` under Common.
