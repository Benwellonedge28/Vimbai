# Source reconciliation 131 — Market Risk and Treasury FX

Pinned source commit: `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Repository context `26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f`. Nine files retrieved to EOF; targeted inspection only. Overall 135/179; Market Risk 9/9; Treasury FX 18/18. No finding closed; no Rust tests executed.

| Source relative to calculations/ | Blob SHA | Requirement |
|---|---|---|
| market_risk/src/lib.rs | e851005b5db0751cb4d79b7a766bcc95b845489f | Preserve exports; detailed consumer review pending. |
| market_risk/src/tests.rs | 53e899be1f8a703464f6765643c73c8f80fed537 | Preserve put-call parity regression; verify canonical pricing equivalence. |
| treasury_fx/src/analytics.rs | 11b1494f27ce809ada9501f0bf6e975aadfbb163 | Preserve analyze_treasury interface; detailed ownership review pending. |
| treasury_fx/src/cash.rs | ba8aaf35fa40b17611a12d67ff424a23e7eaa7ff | Explicit cash threshold instead of default 10000; Calendar owns date arithmetic; Banking/Accounting own reconciliation workflow. |
| treasury_fx/src/derivatives.rs | c58c06fa7b9a1c1e14b57e3e2d351e192ba3a983 | Missing FX must not default to 1; validate OIS versus contractual rate semantics; delegate swaps to Valuation; supplied risk thresholds instead of 1m or 10%. |
| treasury_fx/src/fx_hedging.rs | ea6176bfd54c4f609e609d01337ae084e74444be | Market Data supplies rates; explicit fee model instead of 0.002 or volatility times 0.1; confidence and model parameters explicit; verify potential loss units and factor 100. |
| treasury_fx/src/operations.rs | 81f5ec963ad42395a3beee3dad5e549432d6c916 | Validate missing versus zero monetary input; Treasury owns operations. |
| treasury_fx/src/lib.rs | 2fb690a8709349a85b7c183dec631719e8a5a68e | Preserve exports; consumer verification pending. |
| treasury_fx/src/tests.rs | 641c10c83a4cd16d1c6c5447357ccb374f75b328 | Existing theta quirk versus textbook fixture requires explicit compatibility decision; do not silently change units or convention. |

## Numerical acceptance fixtures
- EUR 100000 at USD/EUR 1.10 = USD 110000; missing rate typed error, not USD 100000. Same currency identity is distinct from missing cross-currency observation.
- Signed exposure +100 and hedge -80 gives residual +20; offset 80% under explicitly supplied convention. Zero exposure ratio undefined.
- Calendar leap-day transition 2024-02-28 + 1 day = 2024-02-29; invalid date explicit error. No local calendar implementation.
- Option parity under zero dividends: C-P=S-K exp(-rT); verify tolerances, expiry, units and theta convention against canonical model.

## Authority and migration gates
Market Risk candidates: loss tail, credit loss, risk weighted exposure compositions. Treasury FX candidates: liquidity, funding, repricing gaps, hedge residual and effectiveness. Common Calendar, Money, Currency, Market Data, Financial Math, Statistics and Valuation remain authoritative. Banking, Accounting, Risk, Treasury and Analytics own workflows and policy. Preserve all interfaces and specialist capabilities until canonical APIs, independent fixtures, consumers and compatibility are verified. OVL-050, 058, 065, 066, 069, 116, 151, 210 remain open. No changes outside Calculations design documents. Next: Performance Measures, Ratios Statements, Tax, Tax Reporting (44 remaining Rust files).
