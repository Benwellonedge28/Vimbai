# Equity domain boundary — Revision 48

Source: `rust/crates/domains/equity/EQUITY-DESIGN.md`, pinned repository commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`; complete continuation retrieval, 64,785 characters; selected ownership passages compared. The design references equity_payroll, capital_valuation and group_accounting, uses Common Money, and distinguishes project outlays from owner contributions. Its illustrative dilution simulator assumes equal economic rights; production must use applicable instrument terms and exact arithmetic.

| Capability | Proposed disposition | Acceptance gate |
|---|---|---|
| Ownership proportions | Delegate generic rational arithmetic to Common; Ownership supplies holdings | Zero denominator explicit; unequal rights separate voting and economic fractions |
| Dilution and anti-dilution | Retain specialised pure formula only if unique; Equity supplies terms | 100 existing shares plus 25 new equal-right shares: old collective fraction 80%; individual unchanged holding fraction falls by 20% relative; no universal anti-dilution rule |
| Dividend allocation | Delegate exact allocation; retain unique class waterfall composition only after comparison | Preference terms supplied; allocated amounts plus explicit residual equal declared total; no declaration or posting |
| Splits and fractional rights | Common arithmetic; Equity supplies ratio and fractional policy | 2:1 split preserves proportional ownership before rounding; residual rights explicit |
| Valuation | Delegate to Common Valuation and Financial Mathematics | No assumed market price; distinguish nominal, carrying and fair values |
| Capital restructuring | Pure numerical composition candidate; Equity owns approvals and lifecycle | No mutation; distinguish capital contribution from project expenditure |
| Consolidation | Accounting owns scope and treatment; preserve unique group math pending equivalence | No inferred control from percentage alone; supplied ownership basis and dates |
| Withholding | Taxation supplies applicable rules; shared numerical evaluation only | No default rate; gross equals net plus withholding and explicit residual |

No new duplicate engines or domain dependencies. Preserve legacy interfaces until canonical APIs exist and equivalence, consumer migration and regression tests pass. Six-decimal wire boundary is not an internal precision ceiling. OVL-059,060,116,148,149,210 remain open; links are candidate relationships, not closure. No Common, Domains or Ledger Core changes. No implementation tests performed.
