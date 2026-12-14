# Catalogue domain boundary — revision 42

Source: rust/crates/domains/catalogue/CATALOGUE-DESIGN.md, pinned repository context ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full continuation retrieval: 111110 characters; selected ownership passages reviewed. The design assigns reusable mathematical algorithms to Calculations and requires mathematical evaluation to reuse Common or Calculations. Detailed assignments below are proposed, not claims of existing implementation.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| Price lists, eligibility, promotion precedence | Catalogue; exclude from Calculations | Caller supplies resolved terms; no product lookup or policy selection |
| Discount, markup, margin | Delegate generic arithmetic to Financial Math | Distinguish cost and selling-price denominators; zero denominator explicit; sequential discounts not silently additive |
| Tiered quantity pricing | Candidate pure composition only if no canonical equivalent | Explicit tier boundaries and graduated versus volume method; reject overlapping or missing tiers unless policy supplies resolution |
| Bundles and allocated discounts | Delegate generic allocation to Common | Sum allocated amounts exactly equals supplied total; deterministic residual handling |
| Quantity and packaging conversion | Units; Commodities for contextual conversion | Reject incompatible dimensions; explicit conversion evidence |
| Currency and rounding | Common Money/Currency | No float monetary authority; explicit rounding stage; no universal two-decimal assumption |
| Tax-inclusive/exclusive arithmetic | Taxation supplies applicable rules; reuse canonical arithmetic | No inferred tax rate; distinguish exemption from missing rate; reconcile gross/net/tax |
| Cost-based pricing | Costing supplies cost basis; generic arithmetic delegated | Distinguish markup from margin; missing cost not zero |
| Specialised pricing composition | Conditional retention only | Demonstrate uniqueness and equivalence before migration; no catalogue state or I/O |

## Verification and migration
Test zero/negative quantities under explicit return semantics, boundary quantities, mixed units, missing rates, zero cost, 100% discounts, rounding residuals, permutation invariance where order is immaterial, and identical offline/online inputs. Preserve existing APIs and features until consumer inventory and equivalence tests pass. Missing canonical APIs block delegation; do not create fallback duplicates. No Common, Catalogue or Ledger Core changes. OVL-058, OVL-116 and OVL-210 remain open; no finding closed.
