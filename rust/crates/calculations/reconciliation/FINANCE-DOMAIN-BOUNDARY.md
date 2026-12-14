# Finance domain boundary — Revision 33

Source: `rust/crates/domains/finance/FINANCE-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Complete continuation retrieval returned 79,254 characters; selected ownership passages reviewed. Historical source observations embedded in the design are not current source verification.

## Evidence and disposition

| Design evidence | Calculations disposition | Verification gate |
|---|---|---|
| Capital valuation supplies NPV, IRR, payback, valuation and capital allocation | Delegate generic algorithms to Common Financial Mathematics and Valuation; retain only distinct numerical compositions | Compare signatures, conventions, cash-flow timing, precision and error behavior; preserve compatibility |
| Finance discounting.rs requires reconciliation with capital_valuation | No new discounting implementation; canonical Common delegation subject to API availability | Zero rate, negative valid rates, irregular dates, multiple or absent IRR roots |
| Cost Accounting supplies operational decision calculations | Preserve unique costing formulas; domain supplies assumptions | Contribution conservation, allocation residuals, infeasible constraints |
| Budgeting supplies forecasting algorithms | Delegate generic forecasting to Statistics; retain unique scenario arithmetic only | Missing data, explicit assumptions, deterministic replay |
| Mathematical calendar must not be duplicated | Consume Common Calendar | Day-count convention, leap days, irregular schedules |
| Corrected calculations must not overwrite decision evidence | Return versioned results; Finance owns durable decision evidence | Reproduce historical result with original inputs and algorithm version |
| Streaming, cancellation, bounded memory and consistent snapshots required by Finance | Pure algorithms accept explicit immutable inputs and caller-controlled resource budgets; runtime and Finance own scheduling, persistence and recovery | Chunk equivalence where mathematically valid; cancellation never returns partial success; no hidden fixed limits |

## Contract

No financing recommendation, approval, tax applicability, insurance coverage decision, trade settlement, persistence, network access or entitlement checks inside pure mathematics. Exact Money and explicit rounding; no universal cents rounding. Missing canonical APIs block migration rather than justify competing fallback formulas. Zero-rate NPV equals undiscounted net cash flows. Numerical uncertainty and solver failure are explicit. Financial planning inputs and scenario selection belong to Finance. No changes to Common or Domains; no deletion authorised. OVL-048,049,058,116,210 remain open pending equivalence and consumer verification.
