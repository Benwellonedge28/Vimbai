# Revision 129 — targeted Market Risk and Treasury FX source reconciliation

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Seven files retrieved through EOF via persistent context; selected lines inspected, not exhaustive semantic review. No implementation or tests executed.

| Source relative to calculations | Blob SHA | Evidence and required correction |
|---|---|---|
| market_risk/src/options.rs | 855bef10fe9c56dd3f4c00cdc54f23176bd572d4 | Local Black-Scholes d1, gamma, theta and vega; fixed theta threshold -10000. Delegate pricing and Greeks to Valuation, normal distribution to Statistics; explicit Greek units, expiry and zero-volatility handling; Risk owns thresholds. |
| market_risk/src/regulatory.rs | 17f1d60a9dcf8405b03ffba371359fabff2e620e | Tier1 and total capital ratios use RWA, leverage uses total assets, liquidity uses net loans. Verify denominator definitions against supplied framework; zero denominator undefined; Regulatory owns applicability. |
| market_risk/src/operational.rs | 3faae8a8a2d4e265ec9d12f4e1a04644b1d3940c | max * 2.5 labelled VaR99.9, capital = VaR * beta; invalid inputs zero. No quantile guarantee; supplied model, confidence, horizon and typed errors; Statistics quantiles, Risk/Regulatory methodology. |
| market_risk/src/fraud.rs | 2e27000b31e105cfc077e08e4a73cb8a6c06e0c9 | Fixed score boundaries 70/40; Audit/Risk owns scoring policy, not probability without calibration. |
| treasury_fx/src/liquidity.rs | c4619a27b81ae5e3ae56d01096d4a00ac450396c | net inflows = liabilities * .1, denominator = outflows - inflows * .75, ASF = liabilities * .95, RSF = liquid assets * .5, fixed coverage thresholds. Replace proxies with supplied classified flows and weights; distinguish inflow cap from multiplication; zero denominator typed undefined; Treasury/Risk/Regulatory policy. |
| treasury_fx/src/cash_forecast.rs | 036e1b2fafd6e71d4ea501a5270034539a1e8700 | Chunk ending cash fallback to starting cash, runway conditional on positive burn. Verify empty horizon and period continuity; no fabricated flows; explicit no depletion versus unknown; Statistics forecasting, Treasury assumptions, specialist gap composition candidate. |
| treasury_fx/src/forwards.rs | 0ee19b7f632daf0205f445b911e1ca4d88e5e218 | MTM = notional * (contract forward rate - current spot), sensitivity uses TIME_TO_DELIVERY constant. Require direction, currencies, actual maturity, market forward curve and discounting; Valuation owns pricing; Treasury FX retains hedge residual composition only. |

## Acceptance specifications (not executed)
- LCR supplied eligible assets 150000 / supplied net outflows 100000 = 150%; zero outflows must have explicit status, not fabricated ratio.
- Under a supplied 75% inflow cap, outflows 100 and eligible inflows 40 yield net outflows 60, not 70; inflows 90 yield 25. Framework applicability outside Calculations.
- Cash opening 100 + receipts 40 - payments 180 = -40; no missing flows silently zero.
- Option expiry intrinsic value and zero volatility must follow explicit model contract; no division by zero. Preserve Greek units and signed positions.
- Max loss alone cannot identify a 99.9% quantile. Missing model/observations must not produce certified VaR.
- Preserve all existing public wrappers until canonical APIs and consumers verified. No Common, Domains or Ledger Core changes. No retirement authorised.

Progress: 120/179 Rust files retrieved, 59 remaining; Market Risk 7/9, Treasury FX 5/18. All 300 findings remain open. Next: market_risk lib/tests; treasury_fx analytics, cash, credit_derivatives, derivatives, exotics, fx_hedging, hedging_analytics, lib, multi_currency, operations, options, payment_optimization, tests.
