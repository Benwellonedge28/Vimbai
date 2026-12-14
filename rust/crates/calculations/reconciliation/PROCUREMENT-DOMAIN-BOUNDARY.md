# Procurement boundary — Revision 65
Source: rust/crates/domains/procurement/PROCUREMENT-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 113,967 characters; selected ownership passages reviewed. PRC-008 assigns cost calculations to Costing; PRC-009 assigns statutory tax calculations to Taxation. Landed cost belongs to Costing. Procurement prohibits independent financial mathematics, tax, insurance valuation and legal interpretation engines. Historical discount transactions can have no balance effect; reconcile with Payables and Accounting.

| Capability | Disposition | Acceptance test |
|---|---|---|
| Weighted bids | Generic weighted arithmetic delegated to Common; Procurement supplies criteria and normalisation | Scores 80 and 90 weighted 0.6 and 0.4 yield 84; missing scores not zero; zero total weight rejected |
| Quote comparison | Pure numerical composition candidate only after existing owner trace | 120 for 12 compatible units equals 10 per unit; incompatible dimensions rejected |
| Quantity discounts | Common arithmetic; Catalogue/Procurement supplies applicable terms | 200 less supplied 5% equals 190; no automatic eligibility |
| Landed cost | Costing owns cost determination; existing cost_accounting specialised composition retained pending equivalence | 100 freight allocated 3:2 yields 60 and 40; residual conserved |
| Currency comparison | Financial Mathematics and Market Data | 100 at supplied target/source rate 1.2 equals 120; missing rate fails |
| Lifecycle cost | Financial Mathematics discounting, Valuation model semantics | 110 due in one year at 10% gives 100 under supplied annual convention |
| Tax and duty | Taxation determines applicability; arithmetic only with supplied parameters | 100 plus supplied 15 tax equals 115; no assumed statutory rate |
| Environmental and insurance | Environmental and Actuarial/Valuation own models | Consume supplied comparable measurements; no duplicated emissions factors or premiums |

No new procurement package. No tender ranking policy, supplier selection, contract interpretation, evidence retrieval, posting or payment execution in Calculations. Exact Money, explicit currency/unit/date conventions, deterministic residuals and historical inputs required. No fallback duplicate if canonical API absent. Preserve existing consumers until equivalence and migration proven. OVL-048, OVL-063, OVL-079, OVL-116, OVL-210 remain open. Common, Domains and Ledger Core unchanged.
