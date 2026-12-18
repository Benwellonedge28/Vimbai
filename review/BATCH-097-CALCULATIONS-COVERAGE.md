# Batch 097: reporting, group, IFRS, equity/payroll and integrity companions

Pinned-source design only. All runtime evidence NotRun. The existing Calculations and Common implementation remains untouched.

| Group | New companions |
|---|---:|
| Reporting | 10 |
| Group Accounting | 11 |
| IFRS models | 9 |
| Equity and Payroll | 10 |
| Financial Integrity suite | 4 |

Exact-path companion coverage after Batch 097: 1,076 of 1,201, with 125 still missing an exact companion. Path presence is not semantic or runtime qualification.

These companions preserve existing defaults, rounding, thresholds, labels and placeholders while identifying where evidence is required to use a result for real financial or assurance decisions. Pure calculations do not authorize funding, transfers, posting, audit opinions or policy changes. Any future corrected behavior that changes a compatibility surface must be explicit and versioned.

| Added companion | Verified source identity |
|---|---|
| [rust/crates/calculations/reporting/src/analysis.rs.md](../rust/crates/calculations/reporting/src/analysis.rs.md) | `236645fc0ed2e3d34b6ce279d4e7af8566dd6f09` |
| [rust/crates/calculations/reporting/src/annual.rs.md](../rust/crates/calculations/reporting/src/annual.rs.md) | `39ab84c48f379dfe73038054a694714a259632ae` |
| [rust/crates/calculations/reporting/src/documents.rs.md](../rust/crates/calculations/reporting/src/documents.rs.md) | `1a19d03fa390860bda89553f746a5072b5e8e886` |
| [rust/crates/calculations/reporting/src/esg.rs.md](../rust/crates/calculations/reporting/src/esg.rs.md) | `527897415fcb92c24903603d7bf4cb9d391a6e22` |
| [rust/crates/calculations/reporting/src/financial.rs.md](../rust/crates/calculations/reporting/src/financial.rs.md) | `06d199b1f326636070c662c1061adffec225782b` |
| [rust/crates/calculations/reporting/src/lib.rs.md](../rust/crates/calculations/reporting/src/lib.rs.md) | `d44c243e2b413fed5e0630036d0ed3589c77b0e3` |
| [rust/crates/calculations/reporting/src/management.rs.md](../rust/crates/calculations/reporting/src/management.rs.md) | `d1952773366df64ec3d8c4b1dbb72723612aa1c7` |
| [rust/crates/calculations/reporting/src/project_accounting.rs.md](../rust/crates/calculations/reporting/src/project_accounting.rs.md) | `c126d35a853bb4a07cc2946f08604aa88eb289e7` |
| [rust/crates/calculations/reporting/src/regulatory.rs.md](../rust/crates/calculations/reporting/src/regulatory.rs.md) | `a2a520ad78a7f7a1220e0000ee7b48300a5a2fff` |
| [rust/crates/calculations/reporting/src/xbrl.rs.md](../rust/crates/calculations/reporting/src/xbrl.rs.md) | `999902d9ac57aa4c7c71e5481e79cda48c35aea4` |
| [rust/tests/financial-integrity/src/lib.rs.md](../rust/tests/financial-integrity/src/lib.rs.md) | `1a3745c7df3c093e8ad84d0ebdf78fbcb91bbeeb` |
| [rust/tests/financial-integrity/tests/invariants.rs.md](../rust/tests/financial-integrity/tests/invariants.rs.md) | `cbfbea919eed734d6f3849186372a7358ddba946` |
| [rust/tests/financial-integrity/tests/parity.rs.md](../rust/tests/financial-integrity/tests/parity.rs.md) | `b3d068d11f37316cb39be37cfa91bdc9097b7db3` |
| [rust/tests/financial-integrity/tests/properties.rs.md](../rust/tests/financial-integrity/tests/properties.rs.md) | `f436571a50666b7455dbf7645d4b60b69bc5ce68` |
| [rust/crates/calculations/ifrs/src/instruments.rs.md](../rust/crates/calculations/ifrs/src/instruments.rs.md) | `8e0c5944060062c087e671ad3e16656578d55633` |
| [rust/crates/calculations/ifrs/src/interim.rs.md](../rust/crates/calculations/ifrs/src/interim.rs.md) | `19f9ff01d831183a91bb2d4ec722dc3612316101` |
| [rust/crates/calculations/ifrs/src/lease_accounting.rs.md](../rust/crates/calculations/ifrs/src/lease_accounting.rs.md) | `2b66abec32d10f3036e60d81973ece304bf11d5c` |
| [rust/crates/calculations/ifrs/src/lease_management.rs.md](../rust/crates/calculations/ifrs/src/lease_management.rs.md) | `78deda27cdf28e680d18e591bdd06f357d2246e3` |
| [rust/crates/calculations/ifrs/src/lib.rs.md](../rust/crates/calculations/ifrs/src/lib.rs.md) | `94617c9b8b772ae61e4735b145576c2aa7a3ace2` |
| [rust/crates/calculations/ifrs/src/provisions.rs.md](../rust/crates/calculations/ifrs/src/provisions.rs.md) | `140f822d28e5d63cfabd14fa4b9180ca62b10f48` |
| [rust/crates/calculations/ifrs/src/revenue.rs.md](../rust/crates/calculations/ifrs/src/revenue.rs.md) | `6a8ea2b7a39b2cc8654391686035a8638e478d8c` |
| [rust/crates/calculations/ifrs/src/segments.rs.md](../rust/crates/calculations/ifrs/src/segments.rs.md) | `cc6160b0b0c092810d3e26cfb75b457c64f3bb1f` |
| [rust/crates/calculations/ifrs/src/share_based.rs.md](../rust/crates/calculations/ifrs/src/share_based.rs.md) | `62d9b81087b6c0b6a5b4d4bba241368e82ec53af` |
| [rust/crates/calculations/equity_payroll/src/eps.rs.md](../rust/crates/calculations/equity_payroll/src/eps.rs.md) | `d40d54944e4f6ea925314de2bfb7200ace584aa7` |
| [rust/crates/calculations/equity_payroll/src/lib.rs.md](../rust/crates/calculations/equity_payroll/src/lib.rs.md) | `0a02c684ce4dcab181e29eb05336cd47e1f883c5` |
| [rust/crates/calculations/equity_payroll/src/partnership.rs.md](../rust/crates/calculations/equity_payroll/src/partnership.rs.md) | `dc559c9cb2edcde097a255ebd9caef322c4e2dd2` |
| [rust/crates/calculations/equity_payroll/src/partnership_changes.rs.md](../rust/crates/calculations/equity_payroll/src/partnership_changes.rs.md) | `dae37433c03a7e140183c9cc5d274e085aad3685` |
| [rust/crates/calculations/equity_payroll/src/partnership_closure.rs.md](../rust/crates/calculations/equity_payroll/src/partnership_closure.rs.md) | `0b026997ee2baaf055ed8c5087f6f45015670d58` |
| [rust/crates/calculations/equity_payroll/src/payroll.rs.md](../rust/crates/calculations/equity_payroll/src/payroll.rs.md) | `9c80b30ccca479ab818661eab7b1b9c3c0eded20` |
| [rust/crates/calculations/equity_payroll/src/payroll_accounting.rs.md](../rust/crates/calculations/equity_payroll/src/payroll_accounting.rs.md) | `d6d545e24d43ccbddb3df09bdb4c23f08d69a973` |
| [rust/crates/calculations/equity_payroll/src/pension.rs.md](../rust/crates/calculations/equity_payroll/src/pension.rs.md) | `d99b7688bab9e2c05915d2a379135a92c65023b0` |
| [rust/crates/calculations/equity_payroll/src/share_capital.rs.md](../rust/crates/calculations/equity_payroll/src/share_capital.rs.md) | `60fbd26912e985841d64960f3723ef4643617c0d` |
| [rust/crates/calculations/equity_payroll/src/share_registry.rs.md](../rust/crates/calculations/equity_payroll/src/share_registry.rs.md) | `3bb255a47a93ff987f530c123a34a3c9ba253135` |
| [rust/crates/calculations/group_accounting/src/divestiture.rs.md](../rust/crates/calculations/group_accounting/src/divestiture.rs.md) | `a18593b54ffcfd17229055ae062825c8f0015641` |
| [rust/crates/calculations/group_accounting/src/pension.rs.md](../rust/crates/calculations/group_accounting/src/pension.rs.md) | `b03543be8342abcd634ebbce9022edd702a20291` |
| [rust/crates/calculations/group_accounting/src/combination.rs.md](../rust/crates/calculations/group_accounting/src/combination.rs.md) | `bc794d3c822b38c0acc8dc7467bdc75df08c947e` |
| [rust/crates/calculations/group_accounting/src/business_combination.rs.md](../rust/crates/calculations/group_accounting/src/business_combination.rs.md) | `3aa912560b16a08a4c0e9a43e15f846f49c08ab7` |
| [rust/crates/calculations/group_accounting/src/impairment.rs.md](../rust/crates/calculations/group_accounting/src/impairment.rs.md) | `d88f24ebd5f0d93e52f84c6e4e341dcbd8c4fc76` |
| [rust/crates/calculations/group_accounting/src/consolidation_views.rs.md](../rust/crates/calculations/group_accounting/src/consolidation_views.rs.md) | `f696cedf383719864340706fa593e6d91e710d11` |
| [rust/crates/calculations/group_accounting/src/lib.rs.md](../rust/crates/calculations/group_accounting/src/lib.rs.md) | `a191d4d5b67af3422eff550358d8f05eac8ceb0c` |
| [rust/crates/calculations/group_accounting/src/partnership.rs.md](../rust/crates/calculations/group_accounting/src/partnership.rs.md) | `90f90965c26fdcfa97085e52c1286d58759eb005` |
| [rust/crates/calculations/group_accounting/src/buyout.rs.md](../rust/crates/calculations/group_accounting/src/buyout.rs.md) | `899b7e12e6f901c11c2db666f02c70ca5bb1530c` |
| [rust/crates/calculations/group_accounting/src/consolidation.rs.md](../rust/crates/calculations/group_accounting/src/consolidation.rs.md) | `cca1fc8106b0b4c21c4784b2cc164b4a22e619aa` |
| [rust/crates/calculations/group_accounting/src/tests.rs.md](../rust/crates/calculations/group_accounting/src/tests.rs.md) | `75b7c8ee406bcf48ea5990696075a17716002a5b` |
