# Transport boundary — Revision 73
Source: rust/crates/domains/transport/TRANSPORT-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 112,669 characters; selected passages reviewed. Costing owns allocation and profitability; Environmental owns emissions; Common Calendar supplies temporal calculations. Historical f64 inventory valuation must not be reproduced.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Fuel efficiency | Transport metric semantics; Common Units and arithmetic | 30 L / 300 km = 10 L/100 km; reciprocal 10 km/L; zero distance undefined |
| Utilisation | Transport defines available capacity and observation window | 8/10 hours = 80%; 8/10 tonnes = 80%; reject incompatible units |
| Journey costing | Costing methodology; unique cost_accounting compositions only | 150 USD / 300 km = 0.50 USD/km; no mixed currency sum |
| Profitability | Costing and Reporting; existing financial ratio mathematics | 500 minus 350 = 150; margin 30%; zero revenue undefined |
| Freight allocation | Common exact allocation; specialised cost allocation only where unique | 120 at 2:1 = 80 and 40; residual conserved |
| Empty distance | Transport defines journey population | 60/300 = 20%; missing distance not zero |
| Scheduling and optimisation | Common Calendar and Statistics; Transport supplies constraints | Explicit time zones, feasible constraints, report infeasibility; no duplicate routing engine |
| Emissions and fuel stock | Environmental and Inventory/Costing | No assumed emission factor or duplicated stock valuation; preserve units and provenance |

No separate Transport calculations package. No trip records, routing execution, ticketing, inventory movements, emissions policy, posting or financial balance authority. Explicit snapshot, denominator, unit, currency, precision and rounding policy; preserve historical results and distinguish corrected estimates. Streaming aggregation must not truncate populations or double count retried journeys. Preserve existing algorithms until canonical API and equivalence verified. OVL-063,079,116,210 remain open. Common, Domains and Ledger Core unchanged.
