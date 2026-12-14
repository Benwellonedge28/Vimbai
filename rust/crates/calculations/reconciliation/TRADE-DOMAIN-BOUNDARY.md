# Trade boundary — Revision 72
Source: rust/crates/domains/trade/TRADE-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 81,176 characters; selected passages reviewed. Trade coordinates customs valuation method and evidence; shared valuation and duty computation delegate to their owners. Trade assembles eligible cost evidence and requests Costing landed-cost calculations.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Customs valuation | Common Valuation; Trade supplies method and evidence | Missing required adjustment is unresolved, not zero |
| Duty arithmetic | Taxation owns determination; existing tax mathematics only where unique | 1000 × supplied 10% = 100; no statutory eligibility inference |
| FX conversion | Common Financial Mathematics and Market Data | EUR 1000 × 1.10 USD/EUR = USD 1100; missing rate fails |
| Landed cost | Costing owns methodology; existing cost_accounting composition candidate | 1000 + 100 freight + 50 eligible duty = 1150; no duplicate costs |
| Freight allocation | Common exact allocation; specialised cost allocation retained only if unique | 200 at 3:1 = 150 and 50; sum conserved |
| Trade financing | Common Financial Mathematics, Calendar; Treasury owns operations | 10000 × 0.06 × 0.5 = 300 simple interest; explicit day count and terms |
| Commodity quantities | Common Commodities and Units | Reject incompatible dimensions; no assumed purity or moisture |
| Historical reconciliation | Preserve input snapshot, currency, method, precision and rate provenance | Corrections produce new results; no rewriting historical evidence |

No separate Trade package. No customs declaration, tariff selection, legal eligibility, payment execution, inventory valuation policy or journal posting. Preserve existing specialised algorithms and compatibility until canonical APIs and equivalence verified. OVL-065,066,079,116,210 remain open. Common, Domains and Ledger Core unchanged.
