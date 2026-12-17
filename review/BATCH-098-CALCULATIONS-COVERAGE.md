# Batch 098: Cost Accounting and Common companions

Pinned-source design only. All runtime evidence NotRun. The existing Calculations and Common implementation remains untouched.

| Group | New companions |
|---|---:|
| Cost Accounting calculations | 28 |
| Common utilities and test | 14 |

Exact-path companion coverage after Batch 098: 1,118 of 1,201, with 83 still missing an exact companion. Path presence is not semantic or runtime qualification.

These companions preserve existing defaults, rounding, thresholds, labels and precision boundaries while identifying where evidence is required to use a result for real financial or assurance decisions. Pure calculations do not authorize funding, transfers, posting, audit opinions or policy changes. Any future corrected behavior that changes a compatibility surface must be explicit and versioned.

| Added companion | Verified source identity |
|---|---|
| [rust/crates/common/src/clock.rs.md](../rust/crates/common/src/clock.rs.md) | `2858d2374a63c5dc1ac3c868957adfd5762f9af5` |
| [rust/crates/common/src/currencies.rs.md](../rust/crates/common/src/currencies.rs.md) | `13388348dddf5744e8a45cab3c223aea784210bc` |
| [rust/crates/common/src/dates.rs.md](../rust/crates/common/src/dates.rs.md) | `c6a2e8b74659c24ef1981631cfe21b09d854d615` |
| [rust/crates/common/src/document_money.rs.md](../rust/crates/common/src/document_money.rs.md) | `fabb46fc940676e3b61a220314d82361ecbcc5a0` |
| [rust/crates/common/src/fx.rs.md](../rust/crates/common/src/fx.rs.md) | `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18` |
| [rust/crates/common/src/hash.rs.md](../rust/crates/common/src/hash.rs.md) | `d594ca880ce8314235789b428afc40426067b420` |
| [rust/crates/common/src/ids.rs.md](../rust/crates/common/src/ids.rs.md) | `15163aa4bfbf170f18c5845733a2be5b1c3f4512` |
| [rust/crates/common/src/iso_currencies.rs.md](../rust/crates/common/src/iso_currencies.rs.md) | `c16034b4a11abc8c199742f77ce7c98422919e23` |
| [rust/crates/common/src/ledger.rs.md](../rust/crates/common/src/ledger.rs.md) | `59a910da33250918945d6c4d50e9ce5c8f9facb4` |
| [rust/crates/common/src/lib.rs.md](../rust/crates/common/src/lib.rs.md) | `73ad8040a697df04af553b24bb660f5b624d1a4a` |
| [rust/crates/common/src/money.rs.md](../rust/crates/common/src/money.rs.md) | `26ce98e6c0dde373f2e631422e5a35ef0e399f94` |
| [rust/crates/common/src/normal.rs.md](../rust/crates/common/src/normal.rs.md) | `659c69aa78b9b26481d995fbf38203db360ca914` |
| [rust/crates/common/src/numbers.rs.md](../rust/crates/common/src/numbers.rs.md) | `527a3822d8574b88cd0b90a815371336839bcd29` |
| [rust/crates/common/tests/secret.rs.md](../rust/crates/common/tests/secret.rs.md) | `fe46cd7d5f4b073683826a7a809c7a98eaf5602a` |
| [rust/crates/calculations/cost_accounting/src/absorption.rs.md](../rust/crates/calculations/cost_accounting/src/absorption.rs.md) | `8424b0713c6b51c1472e46b05a67f219abaf4457` |
| [rust/crates/calculations/cost_accounting/src/activity_based.rs.md](../rust/crates/calculations/cost_accounting/src/activity_based.rs.md) | `705c7e4e4279fccaa29410735924970f7fb00a50` |
| [rust/crates/calculations/cost_accounting/src/actual_cost.rs.md](../rust/crates/calculations/cost_accounting/src/actual_cost.rs.md) | `3b8c47bd8f12d8692f0d15c7b8b4d14e62060ba9` |
| [rust/crates/calculations/cost_accounting/src/budgeted_cost.rs.md](../rust/crates/calculations/cost_accounting/src/budgeted_cost.rs.md) | `84636a26f031479f7c881de865fbdd1d36f4f096` |
| [rust/crates/calculations/cost_accounting/src/cost_accounting_core.rs.md](../rust/crates/calculations/cost_accounting/src/cost_accounting_core.rs.md) | `6b75b2ac500575b2ff7bd31198b743765f08c5fe` |
| [rust/crates/calculations/cost_accounting/src/cost_centre.rs.md](../rust/crates/calculations/cost_accounting/src/cost_centre.rs.md) | `93b48e5f858f92a00c550d65fb061689cbc0306d` |
| [rust/crates/calculations/cost_accounting/src/cost_of_capital.rs.md](../rust/crates/calculations/cost_accounting/src/cost_of_capital.rs.md) | `66581c695c3ebfdc21ceb5a9472e24d24e28f2a0` |
| [rust/crates/calculations/cost_accounting/src/equivalent_units.rs.md](../rust/crates/calculations/cost_accounting/src/equivalent_units.rs.md) | `aa39d97705a2a24c8100af224fe3b26f44a1edf9` |
| [rust/crates/calculations/cost_accounting/src/job_costing.rs.md](../rust/crates/calculations/cost_accounting/src/job_costing.rs.md) | `feacf11e009cc1b13e17f484e06e9bb10bd36eb0` |
| [rust/crates/calculations/cost_accounting/src/labour_variance.rs.md](../rust/crates/calculations/cost_accounting/src/labour_variance.rs.md) | `f02bee20fd0d1f711b3551d5543208c622e7288b` |
| [rust/crates/calculations/cost_accounting/src/lib.rs.md](../rust/crates/calculations/cost_accounting/src/lib.rs.md) | `4350b406470b84ff669dd1e9b13a8e3b1ee76781` |
| [rust/crates/calculations/cost_accounting/src/lifecycle.rs.md](../rust/crates/calculations/cost_accounting/src/lifecycle.rs.md) | `5964de9d0cbf8dfd5ccf96d421128e54e74455de` |
| [rust/crates/calculations/cost_accounting/src/limiting_factor.rs.md](../rust/crates/calculations/cost_accounting/src/limiting_factor.rs.md) | `1db5f017d0d8f5f31ce8d48aa7bf0d4841f6b9d7` |
| [rust/crates/calculations/cost_accounting/src/make_or_buy.rs.md](../rust/crates/calculations/cost_accounting/src/make_or_buy.rs.md) | `0a16b97b40cf8c3bd463feea9b321c8d52ca3126` |
| [rust/crates/calculations/cost_accounting/src/margin_safety.rs.md](../rust/crates/calculations/cost_accounting/src/margin_safety.rs.md) | `f37e4ee41b2bfecb0de6d326f8566f9f7f10e507` |
| [rust/crates/calculations/cost_accounting/src/marginal.rs.md](../rust/crates/calculations/cost_accounting/src/marginal.rs.md) | `967d36c322e591bde647b51551f0dd465b6516e9` |
| [rust/crates/calculations/cost_accounting/src/material_variance.rs.md](../rust/crates/calculations/cost_accounting/src/material_variance.rs.md) | `60fe2562d52c9ca3d66cb11f2c756fabffee7c94` |
| [rust/crates/calculations/cost_accounting/src/order_acceptance.rs.md](../rust/crates/calculations/cost_accounting/src/order_acceptance.rs.md) | `f151db1e0840fc9f46ff4a79d712fd5baca3dca2` |
| [rust/crates/calculations/cost_accounting/src/overhead.rs.md](../rust/crates/calculations/cost_accounting/src/overhead.rs.md) | `3946f459a763c136e78c7c3bd1b5bcf1fd235145` |
| [rust/crates/calculations/cost_accounting/src/overhead_apportionment.rs.md](../rust/crates/calculations/cost_accounting/src/overhead_apportionment.rs.md) | `16b14e1c85fe0df05ebdd86fb0bebf51386452b1` |
| [rust/crates/calculations/cost_accounting/src/overhead_variance.rs.md](../rust/crates/calculations/cost_accounting/src/overhead_variance.rs.md) | `dd6241a2df2478db7a0a88f18e73c5b0f84b5ca8` |
| [rust/crates/calculations/cost_accounting/src/prime_cost.rs.md](../rust/crates/calculations/cost_accounting/src/prime_cost.rs.md) | `c0dd99a0f1d3be843b3b771c0a55d4e460d51ca5` |
| [rust/crates/calculations/cost_accounting/src/standard_cost.rs.md](../rust/crates/calculations/cost_accounting/src/standard_cost.rs.md) | `a09a96980cde4d485101cbc4dae926b11edd8da2` |
| [rust/crates/calculations/cost_accounting/src/target_cost.rs.md](../rust/crates/calculations/cost_accounting/src/target_cost.rs.md) | `fd705e028cb0c1af87e7776fc0288245eaa0a6d1` |
| [rust/crates/calculations/cost_accounting/src/target_costing.rs.md](../rust/crates/calculations/cost_accounting/src/target_costing.rs.md) | `7f3060d558f68d68cb49ebcb6c6866286b42b554` |
| [rust/crates/calculations/cost_accounting/src/throughput.rs.md](../rust/crates/calculations/cost_accounting/src/throughput.rs.md) | `a765a6fd821af69e610091a718ca2e55ec71b3b0` |
| [rust/crates/calculations/cost_accounting/src/total_production_cost.rs.md](../rust/crates/calculations/cost_accounting/src/total_production_cost.rs.md) | `77008829cd5f251f1cde24d55f5cf330627f52f2` |
| [rust/crates/calculations/cost_accounting/src/wire.rs.md](../rust/crates/calculations/cost_accounting/src/wire.rs.md) | `d7deb29b2f1f6cc6d43857dd127e7b8a9814d86a` |
