# File allocation gates - 102
The 43 proposed file contracts are a starting structure, not the complete source tree. Before adding a file, record its unique accounting decision, input/output contract, upstream authority, legacy function mapping and acceptance fixture. Do not generate one engine per industry or one implementation per design document.

| Candidate | Unique responsibility | Exclusion | Acceptance |
|---|---|---|---|
| engine/recognition_identity.rs | Determine economic occurrence and treatment scope | No independent ledger uniqueness store | Retry same occurrence resolves original receipt; changed fact revision cannot silently repost |
| engine/measurement_policy.rs | Select basis, assumptions and treatment | No generic valuation or arithmetic | Missing valuation evidence returns pending |
| statements/reconciliation.rs | Interpret financial statement discrepancies | No matching engine | Consume authoritative matching evidence; correction intent only |
| execution/outcome_resolution.rs | Interpret authoritative commitment status | No adapter commit or receipt fabrication | Timeout remains unknown until verified lookup |
| perspectives/product.rs | Financial treatment of product dimensions | No catalogue or costing engine | Same treatment for equivalent facts from unknown producer |

All paths remain candidates. Existing source paths and exports retained until caller verification, migration evidence and executed tests. No implementation claimed.
