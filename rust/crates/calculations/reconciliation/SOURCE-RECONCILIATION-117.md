# Revision 117 — Assurance source reconciliation

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Automated continuation retrieved all five files to EOF; implementation bodies of four modules examined. Tests not executed; canonical API and consumers unverified.

| File | Blob SHA | Characters | Public interface |
|---|---|---:|---|
| due_diligence.rs | 82e76cfe4ebc993b1128b394e7e96470353fd2f7 | 9710 | assess |
| evidence.rs | 6a88db757c7ea384acc7f733691bfaf40b26dace | 6862 | evaluate |
| going_concern.rs | 58309205844d8b0d6072b88a18ca5e81534b8cb4 | 8830 | assess |
| governance.rs | 7a7252b656ee066696e8d2e7787b84127921f330 | 8379 | assess |
| lib.rs | dfb9403d6ae4a438dc6d78e22162719081d26dae | 1076 | audit_evidence_from_json, going_concern_from_json, corporate_governance_from_json, due_diligence_from_json |

## Evidence and acceptance requirements

- Due diligence: missing numerator/denominator becomes zero; zero profit classified profitable; missing concentration classified diversified. Fixed points 20 loss, 15 leverage above .7, 10 concentration above .3, 10 key person, 5 per legal/regulatory item, 15 environmental, 10 litigation above .5; rating >50 high, >25 medium. Supplier and cybersecurity values echoed but not scored. Preserve legacy output via compatibility boundary; Risk owns model and conclusions; Financial Math owns ratios. Test missing vs zero, zero denominator, supplied weights, checked counts, duplicate issues and exact monetary inputs. Score must not be presented as probability.
- Evidence: reliability=(sufficient+appropriate)/(2N); thresholds .7/.8; required types and reliability factors ignored. Preserve deterministic first-seen type order. Audit owns sufficiency and conclusions. Test N=10, counts 7 and 8 => .75 descriptive score only; empty population undefined; missing flags distinct from false; missing required type blocks conclusion; duplicate evidence identity explicit. Generic counts/proportions belong Common, not new Assurance engine.
- Going concern: fixed date 2024-06-30; current ratio returns assets if liabilities zero, debt ratio defaults 1 when assets zero; adequacy=(operating+financing)/(debt+1), no debt defaults .5; positive combined flow labelled positive operating flow. Only four of six indicators counted. Nonempty financing arrangements treated as committed. Fixed thresholds drive material uncertainty and opinion. Accounting owns assessment, Audit owns opinion, Risk owns model, Treasury owns cash/debt evidence. Test assets 100 liabilities 0 => undefined ratio; debt 100 operating 20 financing 0 => .2 under explicitly supplied simple ratio; operating -10 financing 20 must not imply positive operating cash. Exact Money, explicit date and horizon, no artificial denominator or inferred commitment.
- Governance: 30% independence/diversity fixed; audit committee always compliant; average tenure defaults 5; four meetings imply effectiveness; jurisdiction/code echoed without application. Counts f64; missing counts zero. Compliance/Regulatory own criteria, Audit owns evidence. Test 3/10=.3; reject 11 independent of 10 total; zero board undefined; absent committee evidence unknown; 4 meetings alone not proof. Keep distinct requirement IDs even when area names repeat. No legal conclusions in Calculations.

## Migration gate
Assurance remains transitional. Preserve all four public JSON wrappers and module interfaces until consumer migration, independent exact tests and canonical API verification. Specialist sampling/misstatement projection remains protected pending uniqueness review; these four bodies do not establish a new specialist package. Common, Domains and Ledger Core unchanged. 12/179 Rust files retrieved; 0/300 findings formally closed. Next: Budgeting whole-package retrieval.
