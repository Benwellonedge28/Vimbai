# Batch 100: final Rust companion gaps at the pinned baseline

Pinned-source design only. All runtime evidence NotRun. The existing Calculations and Common implementation remains untouched.

| Group | New companions |
|---|---:|
| Capital Valuation | 16 |
| Ratios and Statements | 16 |
| Scale and test support | 4 |

Exact-path companion coverage after Batch 100: 1,201 of 1,201, with no remaining exact companion gaps inside the audited rust/ prefix. Path presence is not semantic or runtime qualification.

These companions preserve existing defaults, rounding, thresholds, labels and precision boundaries while identifying where evidence is required to use a result for real financial or assurance decisions. Pure calculations do not authorize funding, transfers, posting, audit opinions or policy changes. Any future corrected behavior that changes a compatibility surface must be explicit and versioned.

| Added companion | Verified source identity |
|---|---|
| [rust/tests/scale/src/lib.rs.md](../rust/tests/scale/src/lib.rs.md) | `b6df31014443999f95d808e10dfe96ba465b5a90` |
| [rust/tests/scale/tests/concurrency.rs.md](../rust/tests/scale/tests/concurrency.rs.md) | `6c960b4e772d7368c38017388d0ada24e2b56dc6` |
| [rust/tests/scale/tests/magnitudes.rs.md](../rust/tests/scale/tests/magnitudes.rs.md) | `4bed04b8bf5babd08b9f29bdbabf18c1990febd7` |
| [rust/tests/support/src/lib.rs.md](../rust/tests/support/src/lib.rs.md) | `330ed0d863162aac2f7be5b630e1d0070397d82f` |
| [rust/crates/calculations/capital_valuation/src/growth.rs.md](../rust/crates/calculations/capital_valuation/src/growth.rs.md) | `2303bfff6a59743189502d9bd80529e38bede753` |
| [rust/crates/calculations/capital_valuation/src/acquisition_financing.rs.md](../rust/crates/calculations/capital_valuation/src/acquisition_financing.rs.md) | `d2b86dd9c860beb4e11647f337c179a63d9a5203` |
| [rust/crates/calculations/capital_valuation/src/allocation.rs.md](../rust/crates/calculations/capital_valuation/src/allocation.rs.md) | `28baafa2a445a273d10d81512f66030e4613015d` |
| [rust/crates/calculations/capital_valuation/src/appraisal.rs.md](../rust/crates/calculations/capital_valuation/src/appraisal.rs.md) | `21365c448a7e6bb9d12c27b77621dc3d24f4b5f0` |
| [rust/crates/calculations/capital_valuation/src/capital_budgeting.rs.md](../rust/crates/calculations/capital_valuation/src/capital_budgeting.rs.md) | `dd9a6b0fdb6f3b70ea098292d9ebfc1a269329ac` |
| [rust/crates/calculations/capital_valuation/src/capital_returns.rs.md](../rust/crates/calculations/capital_valuation/src/capital_returns.rs.md) | `d5d93843ee7974eebc7332d6f4fcbbee648fc9b7` |
| [rust/crates/calculations/capital_valuation/src/corporate_events.rs.md](../rust/crates/calculations/capital_valuation/src/corporate_events.rs.md) | `8c7ccf52637140b199fbe76b2c7dfa2b6826c558` |
| [rust/crates/calculations/capital_valuation/src/dcf.rs.md](../rust/crates/calculations/capital_valuation/src/dcf.rs.md) | `97842f6a066fa7b3e153275a953bfe039a78b484` |
| [rust/crates/calculations/capital_valuation/src/irr.rs.md](../rust/crates/calculations/capital_valuation/src/irr.rs.md) | `154d25dfb8753977829a244af23a3f8a54b50fad` |
| [rust/crates/calculations/capital_valuation/src/lib.rs.md](../rust/crates/calculations/capital_valuation/src/lib.rs.md) | `4dbc7212a3a45fe3286b32faa1c72cab560921b9` |
| [rust/crates/calculations/capital_valuation/src/merger.rs.md](../rust/crates/calculations/capital_valuation/src/merger.rs.md) | `fa9b217b88cc6006eac5be4487af451f1b3fa4e2` |
| [rust/crates/calculations/capital_valuation/src/payback.rs.md](../rust/crates/calculations/capital_valuation/src/payback.rs.md) | `dd3a7bf55196a4600634a31f6c7ae72e1bc42014` |
| [rust/crates/calculations/capital_valuation/src/queued.rs.md](../rust/crates/calculations/capital_valuation/src/queued.rs.md) | `10c4a5d53cee18077cb06dfc71431087c64b7491` |
| [rust/crates/calculations/capital_valuation/src/risk_return.rs.md](../rust/crates/calculations/capital_valuation/src/risk_return.rs.md) | `9b5f20ebf552e2078fbb0f23fd6b337e19ac8190` |
| [rust/crates/calculations/capital_valuation/src/time_value.rs.md](../rust/crates/calculations/capital_valuation/src/time_value.rs.md) | `45ad924c662634ea064c4b3102ac3a0a55bbdf7b` |
| [rust/crates/calculations/capital_valuation/src/valuation.rs.md](../rust/crates/calculations/capital_valuation/src/valuation.rs.md) | `04ef39bed1e22525759c609a77e6762c4fb948c4` |
| [rust/crates/calculations/ratios_statements/src/comparative.rs.md](../rust/crates/calculations/ratios_statements/src/comparative.rs.md) | `77e1b1cef492ff9cddeaac78ea3af99c574449f9` |
| [rust/crates/calculations/ratios_statements/src/consolidation.rs.md](../rust/crates/calculations/ratios_statements/src/consolidation.rs.md) | `c0e7e953d78f6bd68315d05da4b080478d8d5187` |
| [rust/crates/calculations/ratios_statements/src/income_statement.rs.md](../rust/crates/calculations/ratios_statements/src/income_statement.rs.md) | `057e69bafc01095526e1c949adaca6924dbadff9` |
| [rust/crates/calculations/ratios_statements/src/interim_reporting.rs.md](../rust/crates/calculations/ratios_statements/src/interim_reporting.rs.md) | `e2b5e31f6e2c0b3fbb940aa667da739ae15ec975` |
| [rust/crates/calculations/ratios_statements/src/investor_metrics.rs.md](../rust/crates/calculations/ratios_statements/src/investor_metrics.rs.md) | `7edd4b40e7dba4c42ad07faede36e418d2cdac81` |
| [rust/crates/calculations/ratios_statements/src/ledger_controls.rs.md](../rust/crates/calculations/ratios_statements/src/ledger_controls.rs.md) | `56c52007f10e830d7c31a0073b83c4589239388f` |
| [rust/crates/calculations/ratios_statements/src/lib.rs.md](../rust/crates/calculations/ratios_statements/src/lib.rs.md) | `f3edc1c6d0a2f3bf43921097db029662ba82cef5` |
| [rust/crates/calculations/ratios_statements/src/management_accounts.rs.md](../rust/crates/calculations/ratios_statements/src/management_accounts.rs.md) | `04bb38b9a4179d02d7ab46dfe984c485ca38bc88` |
| [rust/crates/calculations/ratios_statements/src/management_pack.rs.md](../rust/crates/calculations/ratios_statements/src/management_pack.rs.md) | `cbb4a1a2d58d7e56efbe141b50fa4d2d29a2664b` |
| [rust/crates/calculations/ratios_statements/src/ratio_analysis.rs.md](../rust/crates/calculations/ratios_statements/src/ratio_analysis.rs.md) | `559627fd846597c894e236bd6f75881e66e4404e` |
| [rust/crates/calculations/ratios_statements/src/ratios.rs.md](../rust/crates/calculations/ratios_statements/src/ratios.rs.md) | `8bd9b5e69987b84683bf9163ac6256d2443257ae` |
| [rust/crates/calculations/ratios_statements/src/segment_reporting.rs.md](../rust/crates/calculations/ratios_statements/src/segment_reporting.rs.md) | `52c97c1d03d1c337e80e09a017f84e01eba4219b` |
| [rust/crates/calculations/ratios_statements/src/statements.rs.md](../rust/crates/calculations/ratios_statements/src/statements.rs.md) | `05029f6df182b533871e4a106ae0cc27dac6398d` |
| [rust/crates/calculations/ratios_statements/src/trading_account.rs.md](../rust/crates/calculations/ratios_statements/src/trading_account.rs.md) | `02ea62d83cd14a1c43d031308f21473440b911f6` |
| [rust/crates/calculations/ratios_statements/src/trial_balance.rs.md](../rust/crates/calculations/ratios_statements/src/trial_balance.rs.md) | `07550b71da04566028ad604d25b71071bc2c6347` |
| [rust/crates/calculations/ratios_statements/src/working_capital.rs.md](../rust/crates/calculations/ratios_statements/src/working_capital.rs.md) | `3f82e6ca58fd64e7f029a746f34be29f26c786ad` |

Open the [complete pinned path register](BATCH-100-RUST-REGISTER.md). Next readiness work: individually review contract depth and ownership, bind expected evidence to exact implementation candidates, and execute approved validation. Do not call the product production-ready from exact path coverage.
