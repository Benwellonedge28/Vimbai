# Source reconciliation 130 — Treasury FX

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Persistent repository context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Six files retrieved through EOF; selected implementation lines inspected, not exhaustive semantic review.

| Source under treasury_fx/src | Blob SHA | Evidence and required design correction |
|---|---|---|
| credit_derivatives.rs | 9440d2e1c9f60cfaeb558917ec4bf6386c5a42ef | EXPECTED_LOSS_RATE constant; missing spread falls back to position spread; require explicit model inputs, distinguish missing observations; delegate pricing to Valuation. |
| exotics.rs | 7109ad754531ae47b67de61f7e26734daed19a6d | Local Black-Scholes and Greeks; reconcile exotic model semantics and expiry/zero-volatility boundary with Valuation; validate spot/strike and observation schedule. |
| hedging_analytics.rs | eb9d37a921e1c4291ad1ecd490865a3fc36045c7 | Fixed .05 interest, .15 hedge cost multiplier, .02 basis-risk threshold; supplied rates, model and policy; distinguish missing budget price from supplied fallback. |
| multi_currency.rs | ef913957c45776be895e5c7d6c98971601de6d53 | fixed_pair_rate, .002 spread, .01 non-USD charge; Market Data observations, Financial Math conversion, Currency metadata, explicit fee schedule. Transaction and hedge lifecycle outside pure calculations. |
| payment_optimization.rs | 3b99e7a4c9a16c6dda399c370fb576949efc1791 | Missing string and integer inputs default empty/zero; validate supplied constraints, preserve numerical optimisation candidate pending equivalence; no execution. |
| options.rs | 51e7d33cd97bbd36fcf8a98419bf62ef940157fa | Local Greeks, theta warning -10000; canonical Valuation and Statistics; explicit Greek units and portfolio aggregation, policy outside. |

Acceptance specifications (not executed): debt 100000 at .08 yields interest 8000; shock +.02 yields 10000 and incremental 2000. Missing rate is an error, not .05. Currency conversion must use supplied rate and fee; zero fee differs from missing fee. Expired option intrinsic value and zero-volatility limits must follow canonical model contract. Signed hedge exposure +100 and -80 yields residual +20; preserve units and exact monetary settlement. Compare option pricing across Market Risk, Treasury FX, exotics and IFRS share-based interfaces before migration. No removal or Common changes authorized.

Progress: Treasury FX 11/18, Market Risk 7/9; overall 126/179 retrieved. Remaining in these packages: market_risk lib/tests; treasury_fx analytics, cash, derivatives, fx_hedging, lib, operations, tests. 0/300 findings formally closed. OVL-048,050,051,058,065,066,069,116,151,210 remain open. Canonical API and consumer verification, exhaustive source review and independent tests outstanding.
