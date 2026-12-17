# Batch 099: Tax, Treasury FX, and Market Risk companions

Pinned-source design only. All runtime evidence NotRun. The existing Calculations and Common implementation remains untouched.

| Group | New companions |
|---|---:|
| Tax | 11 |
| Tax Reporting | 9 |
| Treasury FX | 18 |
| Market Risk | 9 |

Exact-path companion coverage after Batch 099: 1,165 of 1,201, with 36 still missing an exact companion. Path presence is not semantic or runtime qualification.

These companions preserve existing defaults, rounding, thresholds, labels and precision boundaries while identifying where evidence is required to use a result for real financial or assurance decisions. Pure calculations do not authorize funding, transfers, posting, audit opinions or policy changes. Any future corrected behavior that changes a compatibility surface must be explicit and versioned.

| Added companion | Verified source identity |
|---|---|
| [rust/crates/calculations/tax/src/capital_gains.rs.md](../rust/crates/calculations/tax/src/capital_gains.rs.md) | `56d4d9d10161ffc913f2d9cad97a57e171a10941` |
| [rust/crates/calculations/tax/src/corporate.rs.md](../rust/crates/calculations/tax/src/corporate.rs.md) | `0348f37436fc0b96e6edc1434f4f3992ae57789e` |
| [rust/crates/calculations/tax/src/filings.rs.md](../rust/crates/calculations/tax/src/filings.rs.md) | `1d0b89c57eacc1e5b63dbaa23402785801d8e3a6` |
| [rust/crates/calculations/tax/src/group.rs.md](../rust/crates/calculations/tax/src/group.rs.md) | `5f95464e6c2f1e79100e8e1ca386f819752eed1a` |
| [rust/crates/calculations/tax/src/lib.rs.md](../rust/crates/calculations/tax/src/lib.rs.md) | `bddcbaf4f2b5979908e85d0b45f60d4783019b32` |
| [rust/crates/calculations/tax/src/rd_credit.rs.md](../rust/crates/calculations/tax/src/rd_credit.rs.md) | `7178b496a86ab0f56967bc33186f7639cfebb743` |
| [rust/crates/calculations/tax/src/returns.rs.md](../rust/crates/calculations/tax/src/returns.rs.md) | `13723bcdecf4e7f743169a19dbb7055002766b64` |
| [rust/crates/calculations/tax/src/risk.rs.md](../rust/crates/calculations/tax/src/risk.rs.md) | `a5df45fba305c2200909c03bd0e00adf57824e76` |
| [rust/crates/calculations/tax/src/service.rs.md](../rust/crates/calculations/tax/src/service.rs.md) | `5360444b7392a46d5cf56c3d594f00dbdd5da513` |
| [rust/crates/calculations/tax/src/statutory.rs.md](../rust/crates/calculations/tax/src/statutory.rs.md) | `e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d` |
| [rust/crates/calculations/tax/src/transfer_pricing.rs.md](../rust/crates/calculations/tax/src/transfer_pricing.rs.md) | `b7fa7eca3254f93e3465b0ffe9451188eb66b5a9` |
| [rust/crates/calculations/tax_reporting/src/credit.rs.md](../rust/crates/calculations/tax_reporting/src/credit.rs.md) | `f8aacbb0ffe35001785d8ae76105c894b473d13a` |
| [rust/crates/calculations/tax_reporting/src/grants.rs.md](../rust/crates/calculations/tax_reporting/src/grants.rs.md) | `7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e` |
| [rust/crates/calculations/tax_reporting/src/group.rs.md](../rust/crates/calculations/tax_reporting/src/group.rs.md) | `f41bde113ba8fb8edd45edd74d3f1a809b783dce` |
| [rust/crates/calculations/tax_reporting/src/lib.rs.md](../rust/crates/calculations/tax_reporting/src/lib.rs.md) | `6acdb6d3a75ab9407000fffee7f6e7fc5f100df1` |
| [rust/crates/calculations/tax_reporting/src/provision.rs.md](../rust/crates/calculations/tax_reporting/src/provision.rs.md) | `f12a7c50b0287fea7911c65d7784a0e29fe51b80` |
| [rust/crates/calculations/tax_reporting/src/risk.rs.md](../rust/crates/calculations/tax_reporting/src/risk.rs.md) | `a5d1662bf61ff8c3e89993a8dad5bf4d5b0e74da` |
| [rust/crates/calculations/tax_reporting/src/tests.rs.md](../rust/crates/calculations/tax_reporting/src/tests.rs.md) | `db41a7a8782d56fe0d2f99b00c54a33c1990fcfe` |
| [rust/crates/calculations/tax_reporting/src/vat.rs.md](../rust/crates/calculations/tax_reporting/src/vat.rs.md) | `f3657575a83c2d99f12cfabf636f3b21d87532e6` |
| [rust/crates/calculations/tax_reporting/src/xbrl.rs.md](../rust/crates/calculations/tax_reporting/src/xbrl.rs.md) | `515166d5e1e9c22819026608681c3b5b5666d953` |
| [rust/crates/calculations/treasury_fx/src/analytics.rs.md](../rust/crates/calculations/treasury_fx/src/analytics.rs.md) | `11b1494f27ce809ada9501f0bf6e975aadfbb163` |
| [rust/crates/calculations/treasury_fx/src/cash.rs.md](../rust/crates/calculations/treasury_fx/src/cash.rs.md) | `ba8aaf35fa40b17611a12d67ff424a23e7eaa7ff` |
| [rust/crates/calculations/treasury_fx/src/cash_forecast.rs.md](../rust/crates/calculations/treasury_fx/src/cash_forecast.rs.md) | `036e1b2fafd6e71d4ea501a5270034539a1e8700` |
| [rust/crates/calculations/treasury_fx/src/credit_derivatives.rs.md](../rust/crates/calculations/treasury_fx/src/credit_derivatives.rs.md) | `9440d2e1c9f60cfaeb558917ec4bf6386c5a42ef` |
| [rust/crates/calculations/treasury_fx/src/derivatives.rs.md](../rust/crates/calculations/treasury_fx/src/derivatives.rs.md) | `c58c06fa7b9a1c1e14b57e3e2d351e192ba3a983` |
| [rust/crates/calculations/treasury_fx/src/exotics.rs.md](../rust/crates/calculations/treasury_fx/src/exotics.rs.md) | `7109ad754531ae47b67de61f7e26734daed19a6d` |
| [rust/crates/calculations/treasury_fx/src/forwards.rs.md](../rust/crates/calculations/treasury_fx/src/forwards.rs.md) | `0ee19b7f632daf0205f445b911e1ca4d88e5e218` |
| [rust/crates/calculations/treasury_fx/src/fx_hedging.rs.md](../rust/crates/calculations/treasury_fx/src/fx_hedging.rs.md) | `ea6176bfd54c4f609e609d01337ae084e74444be` |
| [rust/crates/calculations/treasury_fx/src/fx_rates.rs.md](../rust/crates/calculations/treasury_fx/src/fx_rates.rs.md) | `0b9923cfd69b2958b0b971ae09b5b03ea7497ee7` |
| [rust/crates/calculations/treasury_fx/src/fx_translation.rs.md](../rust/crates/calculations/treasury_fx/src/fx_translation.rs.md) | `2b65ce40a2afeba6ce642fd2ec2bf200c672c6aa` |
| [rust/crates/calculations/treasury_fx/src/hedging_analytics.rs.md](../rust/crates/calculations/treasury_fx/src/hedging_analytics.rs.md) | `eb9d37a921e1c4291ad1ecd490865a3fc36045c7` |
| [rust/crates/calculations/treasury_fx/src/lib.rs.md](../rust/crates/calculations/treasury_fx/src/lib.rs.md) | `2fb690a8709349a85b7c183dec631719e8a5a68e` |
| [rust/crates/calculations/treasury_fx/src/liquidity.rs.md](../rust/crates/calculations/treasury_fx/src/liquidity.rs.md) | `c4619a27b81ae5e3ae56d01096d4a00ac450396c` |
| [rust/crates/calculations/treasury_fx/src/multi_currency.rs.md](../rust/crates/calculations/treasury_fx/src/multi_currency.rs.md) | `ef913957c45776be895e5c7d6c98971601de6d53` |
| [rust/crates/calculations/treasury_fx/src/operations.rs.md](../rust/crates/calculations/treasury_fx/src/operations.rs.md) | `81f5ec963ad42395a3beee3dad5e549432d6c916` |
| [rust/crates/calculations/treasury_fx/src/options.rs.md](../rust/crates/calculations/treasury_fx/src/options.rs.md) | `51e7d33cd97bbd36fcf8a98419bf62ef940157fa` |
| [rust/crates/calculations/treasury_fx/src/payment_optimization.rs.md](../rust/crates/calculations/treasury_fx/src/payment_optimization.rs.md) | `3b99e7a4c9a16c6dda399c370fb576949efc1791` |
| [rust/crates/calculations/treasury_fx/src/tests.rs.md](../rust/crates/calculations/treasury_fx/src/tests.rs.md) | `641c10c83a4cd16d1c6c5447357ccb374f75b328` |
| [rust/crates/calculations/market_risk/src/credit.rs.md](../rust/crates/calculations/market_risk/src/credit.rs.md) | `39f40233b98489d1b0e9813a9e17be9c75ff5827` |
| [rust/crates/calculations/market_risk/src/distress.rs.md](../rust/crates/calculations/market_risk/src/distress.rs.md) | `53b599013f25a102a00080b12e19a1e7ec7357ab` |
| [rust/crates/calculations/market_risk/src/fraud.rs.md](../rust/crates/calculations/market_risk/src/fraud.rs.md) | `2e27000b31e105cfc077e08e4a73cb8a6c06e0c9` |
| [rust/crates/calculations/market_risk/src/lib.rs.md](../rust/crates/calculations/market_risk/src/lib.rs.md) | `e851005b5db0751cb4d79b7a766bcc95b845489f` |
| [rust/crates/calculations/market_risk/src/operational.rs.md](../rust/crates/calculations/market_risk/src/operational.rs.md) | `3faae8a8a2d4e265ec9d12f4e1a04644b1d3940c` |
| [rust/crates/calculations/market_risk/src/options.rs.md](../rust/crates/calculations/market_risk/src/options.rs.md) | `855bef10fe9c56dd3f4c00cdc54f23176bd572d4` |
| [rust/crates/calculations/market_risk/src/regulatory.rs.md](../rust/crates/calculations/market_risk/src/regulatory.rs.md) | `17f1d60a9dcf8405b03ffba371359fabff2e620e` |
| [rust/crates/calculations/market_risk/src/tests.rs.md](../rust/crates/calculations/market_risk/src/tests.rs.md) | `53e899be1f8a703464f6765643c73c8f80fed537` |
| [rust/crates/calculations/market_risk/src/var.rs.md](../rust/crates/calculations/market_risk/src/var.rs.md) | `e71e2be975a43f066e804dc3ea93e62505ff11d3` |
