# Logistics domain boundary — Revision 55

Source: `rust/crates/domains/logistics/LOGISTICS-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Full continuation retrieval: 105,535 characters; selected ownership passages reviewed, not a source audit.

Evidence: Logistics defines shipment-level optimisation objectives and constraints; Transport owns vehicle-level route planning; shared calculation infrastructure owns reusable optimisation algorithms. Logistics explicitly excludes duplicate allocation, absorption, profitability and monetary engines. Environmental owns emissions methodology. The six-decimal wire convention is not a physical precision limit.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| Shared freight cost | Costing supplies drivers; delegate generic allocation to Common; retain unique cost accounting compositions only | Allocate 100 monetary units with weights 1:2:3; rounded shares sum exactly to 100; deterministic residual assignment; reject all-zero weights unless explicit policy |
| Handling and absorption | Existing cost_accounting algorithms, conditional on equivalence | Explicit activity quantities and rates; no double counting; reject incompatible units |
| Capacity utilisation | Common ratio and Units; Logistics supplies capacity and cargo facts | 750 kg / 1000 kg = 75%; zero capacity undefined; 1100 kg reports overload, never silently clamps |
| Freight distance costing | Common quantity and Money arithmetic; Costing supplies applicable drivers | 120 km × 2 monetary units/km = 240; reject incompatible dimensions; no implicit rate |
| Shipment profitability | Existing financial/costing mathematics; no new profit engine | Explicit revenue and attributable costs, same currency or validated conversion; missing cost not zero |
| Route and shipment optimisation | Common Statistics solver; Logistics/Transport supply respective objectives | Infeasible constraints reported; no fabricated feasible result; deterministic tie policy where required |
| Delivery performance | Analytics defines eligible population and window; Common Statistics computes ratios | 9 eligible on-time deliveries of 10 = 90%; empty population undefined; no assumed eligibility |
| Emissions allocation | Environmental supplies methodology and factors; generic arithmetic delegated | Explicit factor units and version; no independent emissions policy or default factor |

## Invariants and migration
Pure functions accept immutable numerical inputs; no dispatch, custody, scheduling, cargo reservation, persistence, network or journal effects. Physical dimensions and precision are independent of financial wire scale. Allocation conservation does not establish operational concurrency safety: Logistics owns claims and duplicate-consumption prevention. Missing canonical APIs block migration; preserve existing consumers and verify differential, property and boundary tests before retirement. No new logistics calculations package justified by reviewed evidence. OVL-116 and OVL-210 remain open; no findings closed. Common, Domains and Ledger Core unchanged.
