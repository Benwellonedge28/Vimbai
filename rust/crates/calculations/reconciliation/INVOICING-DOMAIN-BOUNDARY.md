# Invoicing domain boundary — revision 53

Evidence: rust/crates/domains/invoicing/INVOICING-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval: 72,748 characters; selected ownership passages reviewed. No Rust implementation equivalence asserted.

The source assigns tax applicability, rates, exemptions and calculations to Taxation; requires authoritative tax-treatment evidence rather than assuming discounts reduce taxable amounts; rejects universal two-decimal rounding and one-cent discrepancy tolerance; preserves issued document versions. Interest and financing use authoritative Finance or calculation capabilities.

| Capability | Boundary and disposition | Acceptance test |
|---|---|---|
| Line extension | Delegate exact quantity × price arithmetic to Common; Invoicing supplies compatible units | Fractional quantities, zero quantity, incompatible units and overflow |
| Discount stacking | Invoicing supplies ordered eligible discounts; reuse Common percentage arithmetic; specialised composition only if unique | Fixed then percentage differs from reverse order; reject ambiguous ordering; zero-value invoice |
| Tax-inclusive extraction | Taxation supplies approved basis, rates and compounding order; tax package retains only unique numerical formulas | Zero rate, multiple taxes, exempt versus unknown, inclusive/exclusive round trip under declared rounding |
| Discount tax basis | Taxation supplies treatment per discount and tax component; never infer universal reduction | Same discount with taxable-base reduction and without reduction yields distinct supplied-policy results |
| Rounding | Common Money and Currency execute explicit rounding; no universal cent tolerance | Zero-, two-, three-decimal currency policies; residual allocated exactly; no silent discrepancy |
| Credit notes | Invoicing owns document and adjustment lifecycle; Common exact proportional allocation | Partial credits conserve original amounts and residual; repeated input is deterministic, not a posting |
| Financing | Delegate interest and schedule arithmetic to Financial Mathematics and Calendar | Zero rate, irregular dates, explicit day count |
| Historical reproduction | Caller supplies original inputs, versions and rounding; no storage or policy lookup in Calculations | Reproduce original result after rate change; missing historical inputs return explicit failure |

No new invoicing package authorised. No tax determination, invoice issuance, customer eligibility, document storage, revenue recognition or ledger posting in Calculations. Missing canonical APIs block migration; retain compatibility until numerical equivalence and consumers are verified. OVL-116, OVL-153, OVL-154 and OVL-210 remain open. These are proposed design boundaries, not implementation changes.
