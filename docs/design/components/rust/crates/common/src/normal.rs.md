# normal.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `659c69aa78b9b26481d995fbf38203db360ca914`. Complete source inspected. D2 candidate; proposed interfaces, unclaimed local draft.

## Authority and observations
This is statistical normal distribution and Black-Scholes, not general normalization. erf uses series with fixed threshold and iteration count; comment claims compensation but loop uses ordinary sum. CDF subtractive cancellation loses extreme lower tails. d1_d2 divides by volatility and sqrt(time) without domain validation. Black-Scholes assumes European options without dividends. payload_text conflates missing and wrong type; it is unrelated to statistical model authority.

## Proposed contract
`ModelInput { spot, strike, years, rate, volatility }`, `ModelPolicy { version, tolerance, work_budget }`, `ModelEstimate { value, error_bound, model_revision }`; checked finite positive spot/strike, nonnegative time/volatility, finite rate; reject invalid inputs. At expiry return intrinsic payoff; at zero volatility use discounted deterministic payoff. Compute log-moneyness with stable log difference, checked discount factor and intermediate finiteness. Use reviewed numerical approximation with documented domain and error bound; evaluate complementary tail directly instead of subtracting nearly equal values. Iteration stops on certified error target or returns convergence/budget error; algorithm constants justified by accuracy analysis, not arbitrary business ceilings. No unsupported precision claims. Verify nonnegative prices, upper/lower no-arbitrage bounds and put-call parity within stated error; do not silently clamp significant violations. Model output approximate, not exact Money; posting boundary explicit valuation policy and evidence. Dividend/other models separate versioned extensions, not silently assumed.

## Payload compatibility and integration
`payload_text` legacy wrapper remains until common input validation authority established; proposed typed field reader distinguishes Missing/Null/Invalid/Present and validates length/encoding per schema. Database read delegates rather than duplicates. Risk/treasury/options consumers reconcile model assumptions and error handling. Pure deterministic functions, no network, no secrets, Safe Rust; resource budget for batch calculations and cancellation. Reference high-precision oracle and adversarial domain tests.

## Acceptance criteria
1. CDF monotonic and bounded.
2. Tail accuracy checked against reference oracle.
3. Invalid spot or strike rejected.
4. Negative time or volatility rejected.
5. Expiry equals intrinsic payoff.
6. Zero volatility uses deterministic limit.
7. Nonfinite intermediate returns error.
8. Put-call parity within declared tolerance.
9. Budget exhaustion explicit.
10. Missing and malformed payload text distinguished.
