# Batch 096: five Calculation crate companion queues closed

Pinned-source design only. All runtime evidence NotRun. The existing Calculations and Common implementation remains untouched.

| Group | New companions |
|---|---:|
| Budgeting | 8 |
| Advisory | 7 |
| Assurance | 5 |
| Variance | 4 |
| Performance Measures | 8 |

Exact-path companion coverage after Batch 096: 1,032 of 1,201, with 169 still missing an exact companion. Path presence is not semantic or runtime qualification.

These companions preserve existing defaults, rounding, thresholds, labels and placeholders while identifying where evidence is required to use a result for real financial or assurance decisions. Pure calculations do not authorize funding, transfers, posting, audit opinions or policy changes. Any future corrected behavior that changes a compatibility surface must be explicit and versioned.

| Added companion | Verified source identity |
|---|---|
| [rust/crates/calculations/performance_measures/src/controls.rs.md](../rust/crates/calculations/performance_measures/src/controls.rs.md) | `9b8b12ca990680945fbcf30bfbac3776e6632fb8` |
| [rust/crates/calculations/performance_measures/src/fx.rs.md](../rust/crates/calculations/performance_measures/src/fx.rs.md) | `312bca9e0d0f4cda64a35d2766563a810533430f` |
| [rust/crates/calculations/performance_measures/src/inventory.rs.md](../rust/crates/calculations/performance_measures/src/inventory.rs.md) | `40d3d29c5a45b36d465ceb8affb33968815a8697` |
| [rust/crates/calculations/performance_measures/src/lib.rs.md](../rust/crates/calculations/performance_measures/src/lib.rs.md) | `aa616326dbfc8c4b42f3d4f842d501213f92231e` |
| [rust/crates/calculations/performance_measures/src/profit.rs.md](../rust/crates/calculations/performance_measures/src/profit.rs.md) | `a02aa8cd154a6cfc450ad20d49e9b8cff50207e4` |
| [rust/crates/calculations/performance_measures/src/realizable.rs.md](../rust/crates/calculations/performance_measures/src/realizable.rs.md) | `dbeb1ed9ad9290453089ea6afdf46efea6dd78a1` |
| [rust/crates/calculations/performance_measures/src/scorecard.rs.md](../rust/crates/calculations/performance_measures/src/scorecard.rs.md) | `1a83ac6e95fa8fc4e3ff82cc07ee6b0dd9cf5d07` |
| [rust/crates/calculations/performance_measures/src/tests.rs.md](../rust/crates/calculations/performance_measures/src/tests.rs.md) | `82fca7b88f2332549a67ad10b495ecbd999680b9` |
| [rust/crates/calculations/variance/src/generic.rs.md](../rust/crates/calculations/variance/src/generic.rs.md) | `4947045ea28f4d6e39b6a6f7aa682d0554b767ca` |
| [rust/crates/calculations/variance/src/labour.rs.md](../rust/crates/calculations/variance/src/labour.rs.md) | `1d1ce6474f7995b15d4bb94c9df31e0dadca8d15` |
| [rust/crates/calculations/variance/src/lib.rs.md](../rust/crates/calculations/variance/src/lib.rs.md) | `0ac38cf225ff6aa1295798062daeaeaf28957a55` |
| [rust/crates/calculations/variance/src/sales.rs.md](../rust/crates/calculations/variance/src/sales.rs.md) | `0eb71df2e458442a4cfc01c0d8d72393403da21c` |
| [rust/crates/calculations/budgeting/src/budget.rs.md](../rust/crates/calculations/budgeting/src/budget.rs.md) | `e975c9bd05bd7aefe245fb3d684641b2b3dd7460` |
| [rust/crates/calculations/budgeting/src/capex.rs.md](../rust/crates/calculations/budgeting/src/capex.rs.md) | `4b420ec338b543c2a9b04b4029b413d8ebcd610c` |
| [rust/crates/calculations/budgeting/src/cash.rs.md](../rust/crates/calculations/budgeting/src/cash.rs.md) | `447913e0ddaff243ada5455b3bb33823ed71efbe` |
| [rust/crates/calculations/budgeting/src/flexible.rs.md](../rust/crates/calculations/budgeting/src/flexible.rs.md) | `2c8b6c60ff689279c0c25478c31d9c7c0f4c74de` |
| [rust/crates/calculations/budgeting/src/forecasting.rs.md](../rust/crates/calculations/budgeting/src/forecasting.rs.md) | `54d2d4e35b38306350987b5dce477c9c7f0ca8e9` |
| [rust/crates/calculations/budgeting/src/lib.rs.md](../rust/crates/calculations/budgeting/src/lib.rs.md) | `2720f80167ccbab099d0331cd4dde46c64f73dae` |
| [rust/crates/calculations/budgeting/src/master.rs.md](../rust/crates/calculations/budgeting/src/master.rs.md) | `d13b578b8cee4db3d8bda6397d40d94e48edf215` |
| [rust/crates/calculations/budgeting/src/zero_based.rs.md](../rust/crates/calculations/budgeting/src/zero_based.rs.md) | `d1868a348a61ce4667c8369cf9d2aba20bd97326` |
| [rust/crates/calculations/assurance/src/due_diligence.rs.md](../rust/crates/calculations/assurance/src/due_diligence.rs.md) | `82e76cfe4ebc993b1128b394e7e96470353fd2f7` |
| [rust/crates/calculations/assurance/src/evidence.rs.md](../rust/crates/calculations/assurance/src/evidence.rs.md) | `6a88db757c7ea384acc7f733691bfaf40b26dace` |
| [rust/crates/calculations/assurance/src/going_concern.rs.md](../rust/crates/calculations/assurance/src/going_concern.rs.md) | `58309205844d8b0d6072b88a18ca5e81534b8cb4` |
| [rust/crates/calculations/assurance/src/governance.rs.md](../rust/crates/calculations/assurance/src/governance.rs.md) | `7a7252b656ee066696e8d2e7787b84127921f330` |
| [rust/crates/calculations/assurance/src/lib.rs.md](../rust/crates/calculations/assurance/src/lib.rs.md) | `dfb9403d6ae4a438dc6d78e22162719081d26dae` |
| [rust/crates/calculations/advisory/src/audit.rs.md](../rust/crates/calculations/advisory/src/audit.rs.md) | `8364e0472195716af85d98aa84aa1b0e763818f7` |
| [rust/crates/calculations/advisory/src/contracts.rs.md](../rust/crates/calculations/advisory/src/contracts.rs.md) | `7cdf42262de177c0a56c18522090342516c9bec8` |
| [rust/crates/calculations/advisory/src/lib.rs.md](../rust/crates/calculations/advisory/src/lib.rs.md) | `6192ece76391ebc782a0b61367f5e98a0a8517bd` |
| [rust/crates/calculations/advisory/src/portfolios.rs.md](../rust/crates/calculations/advisory/src/portfolios.rs.md) | `e6e592f532f631a68beda82e4fb7b395f3fa4a36` |
| [rust/crates/calculations/advisory/src/studies.rs.md](../rust/crates/calculations/advisory/src/studies.rs.md) | `5821f72150445daa70784d4ab2c2343f8e651837` |
| [rust/crates/calculations/advisory/src/substantive_testing.rs.md](../rust/crates/calculations/advisory/src/substantive_testing.rs.md) | `c25c34127e4550a9077d933a87e03837e16689cf` |
| [rust/crates/calculations/advisory/src/treasury.rs.md](../rust/crates/calculations/advisory/src/treasury.rs.md) | `4327f792573bbe241e407941d6f99882761a58d9` |
