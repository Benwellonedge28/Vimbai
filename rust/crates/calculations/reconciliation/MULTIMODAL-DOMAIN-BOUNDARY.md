# Multimodal domain boundary — revision 58

Source: rust/crates/domains/multimodal/MULTIMODAL-DESIGN.md, pinned commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Complete continuation retrieval 81,045 characters; selected passages reviewed. Design assigns recognition confidence to Multimodal, states recognition confidence shall not be treated as financial authorisation, and requires reproducible financial calculations. Numeric exact-match and confidence calibration are evaluation metrics.

| Capability | Disposition and acceptance |
|---|---|
| Numeric extraction | Multimodal owns recognition and evidence; Common parsing and Internationalisation handle explicit locale. Ambiguous 1,234 must not be silently interpreted. |
| Confidence calibration | Common Statistics supplies generic calibration methods; Multimodal owns model evaluation and population. A score of 0.9 is not necessarily a calibrated probability. |
| Numeric exact-match | Multimodal defines comparison population and normalization; generic ratios delegated. 90 correct of 100 eligible observations = 90%; empty population undefined. |
| Formula recognition | Multimodal extracts expressions; only validated typed operands and supported method identifiers enter pure calculations. No arbitrary code evaluation. |
| Document totals | Reuse exact Money and applicable tax/cost formulas; 100+15=115 verifies arithmetic only, not authenticity, tax applicability or authorisation. Explicit currency and rounding required. |
| Measurement conversion | Common Units; incompatible dimensions rejected; uncertainty retained rather than rounded away. |
| Uncertainty propagation | Common Statistics; supplied dependence assumptions required, no automatic independence or multiplication of confidence scores. |
| Financial authority | Accounting recognition and Ledger Core posting external; no automatic posting, OCR, model management, document storage or identity checks in Calculations. |

Preserve original extracted evidence outside Calculations; typed inputs distinguish missing, ambiguous and confirmed values. Results deterministic for identical validated inputs, method versions and precision policy. No new Multimodal package justified. OVL-116 and OVL-210 remain open pending canonical API availability and equivalence. No domain or repository edits authorised.
