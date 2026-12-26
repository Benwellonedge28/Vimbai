# B431 — Existing feature and original-design preservation audit

Repository: Benwellonedge28/Vimbai. Pinned main: `19cc93c59c6255c462c6d475ecda1d590524d1c0`. Source archive: revision 430 SHA-256 `5d309ec9f9407e7f975bba1703014bdcba72b2bba6b23e42d99bef3df70f72fa`. All 330 prior manifest entries verified.

## Authority and non-loss guarantee

The planned import is an **additive design-evidence archive** under `docs/reconciliation/`, absent on the pinned main. Do not replace, remove, rename or rewrite any existing authoritative design, runtime source, Cargo manifest, lockfile, existing schema, executable test, workflow or deployment file. Existing repo files remain authoritative where previously designated; proposed reconciled designs and preserved originals do not establish new authority or D4 admission. The historical originals in baseline-evidence are archival evidence only, not competing master designs.

All 330 candidate documents from revision 430 were checked against mapped canonical paths. 18 exact source-path counterparts occur in the pinned trees (17 Common, one Ledger Core); 312 candidate documents have no directly corresponding file at those mapped paths. This does not mean the latter capabilities are absent from the implementation. The Accounting boundary file is additive and does not replace the existing Accounting design. Complete recursive tree inventories were retrieved for the three relevant component roots and docs/architecture; the comparison is scoped, not a full repository behavioral audit.

## Direct counterpart comparison

Every original counterpart was retrieved in full as UTF-8 and locally recomputed as a Git blob. All 18 computed SHA-1 values match the pinned repository. All 18 candidate texts differ from the originals; none contains the complete original byte sequence. Therefore the candidate designs must not be represented as lossless replacements, regardless of their byte lengths. To retain the entire original specification, the 18 originals are now included byte-for-byte at `baseline-evidence/<original repository path>`. Each has its own manifest hash. No candidate text is removed.

| Existing authoritative repository path | Original bytes | Candidate bytes | Original Git blob | Exact original SHA-256 |
|---|---:|---:|---|---|
| `rust/crates/common/COMMON-DESIGN.md` | 80,677 | 765,241 | `20b75c7e5d886b8e054936f8b787249acbd42aaf` | `851d61b019323fd8e263e273be6945618983fed98483bed82caae1e8a29d787e` |
| `rust/crates/common/actuarial/ACTUARIAL-DESIGN.md` | 135,179 | 159,693 | `123943ac36d3c75931b5ebe23c74d00effa22137` | `53a40979ee56f48f02f8a8e6f80765ea988dde985eaa56ef1563cd3e7fe18fd7` |
| `rust/crates/common/calendar/CALENDAR-DESIGN.md` | 112,335 | 131,800 | `94e7f702d5e14c2a68409efc01699015f4f31e11` | `243b815432de96f9b3d01a245babd981c6e940525c6a9774b38f2c995e128f2b` |
| `rust/crates/common/classification/CLASSIFICATION-DESIGN.md` | 105,975 | 75,341 | `b56c73111d55faf0e16dea4d5e64b85ee1e7723e` | `373ae66b6a2e0d149d2deb3a9b567e06ffc2b09ffb6e11f38753b046119081ef` |
| `rust/crates/common/commodities/COMMODITIES-DESIGN.md` | 110,002 | 74,175 | `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f` | `d0ccf7d14068370cb3d70230312b14576d245272445d7b25c14dd072435db674` |
| `rust/crates/common/contracts/CONTRACTS-DESIGN.md` | 138,115 | 88,732 | `295e61934bf3f6b7f895f89fda4acac56a06d970` | `06b40de64998b609c9b36a3cd5e6a167f33bdba007c74fd783107c01b0a2856f` |
| `rust/crates/common/currency/CURRENCY-DESIGN.md` | 67,734 | 90,195 | `5182f7e3b4c568b4928582775f023bce7c8ae712` | `3eec3c0caf60646514b36a25e7c39588ced53433c191b2998e9db71a6cdce9f9` |
| `rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md` | 122,042 | 73,612 | `20cd9052b778ea455d540bd00769872ce47399e0` | `e61f6442f0c3910259272ac41b6635185b1fc09d465c73d82f58ea80ab49a8de` |
| `rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md` | 119,868 | 136,059 | `aaf25aab10e376d01c374a42d373fae98a836e86` | `bf4c62c8efb005e29703dcdccad562ade1dd291181da8c1109bcca9f826d00f9` |
| `rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md` | 94,195 | 120,590 | `027a0a043adc0c03874e80f8c0e63d54b5bc2bbc` | `130c0ae2ead9333ce7b94ad9de6b94592ec105b5aa81d3f174ba3a27b8fb5676` |
| `rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md` | 111,966 | 94,656 | `0d6c56d878649ac717061b1866a3c49567cf1ccf` | `160bec9fa4ee428c91a6441eba58ad622e3e166bfc34eda825cda1271a839fe1` |
| `rust/crates/common/market_data/MARKET-DATA-DESIGN.md` | 134,444 | 170,415 | `bae53cddb130fea9e866167b79fc828ba6ac73ac` | `e2d4a673d5ab982e4d22e18f80a16f6f7918a55b008c09a83cb6f0424f9bf78d` |
| `rust/crates/common/standards/STANDARDS-DESIGN.md` | 122,538 | 76,094 | `15f8923e25d4163a8f2c3c89e8f33e550484bbed` | `431040b355c04447a5ee5422c0a973eb42bfbe78d2c28be90541573d890bf9ca` |
| `rust/crates/common/statistics/STATISTICS-DESIGN.md` | 145,247 | 137,005 | `d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3` | `8c73c4b2eeabed188fb1d4afed1df035c47d643a8f65bb6162995b9a8d6bd08f` |
| `rust/crates/common/units/UNITS-DESIGN.md` | 105,842 | 78,632 | `9d90742eb0d3b764136a062c43311490ec6462e2` | `648e59ac4fd7f279cccbcd8b40575af2d920f3b40f8702f832e7e9ddd9a74f5b` |
| `rust/crates/common/valuation/VALUATION-DESIGN.md` | 141,510 | 195,736 | `3b1e0352940bf0e44552fb998ffdd1cf564eca36` | `1168033c54fe00880dc95602b8ec3171484cbd85d21f276dd94dead7e457cc0e` |
| `rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md` | 102,159 | 57,480 | `e72ed406ace20b4fbe4012841a8c694b2fe944f4` | `afaa82bb70c3dc28386b7ddfaeedb6f089ef5a75cadc639fbb21ff40c447d90d` |
| `rust/crates/kernel/ledger-core/LEDGER-DESIGN.md` | 89,341 | 1,769,959 | `4bea505c8c096a97584d41667e71b28d9d6495eb` | `008aa2e0cc992bc54eebdc552acbd1c8c7a2bdfa88f7a45277bc2a05b5999a0e` |

## Reconciliation status and feature retention limitations

The comparison found text-level differences in 18/18 master designs. Exact historical content is preserved in all 18 snapshots, including every original requirement, proposed path and algorithm, example, acceptance criterion, and operational feature recorded in them. Keeping originals available does not establish that every feature has a corresponding approved semantic disposition in the revised designs. Heading and token similarity are insufficient to prove parity. All semantic gaps, contradictory authorities, unchanged legacy contracts, and open gates remain open for explicit source-backed qualification. No source functionality is removed by this proposed import. An eventual replacement PR requires a separate one-to-one feature/requirement reconciliation (original location, controlling new location, disposition, reason, test and approval); no omission may be treated as withdrawal.

## Pinned existing source and manifest inventory

The following baseline file identities are recorded for post-import verification; the proposed PR must contain additions only under docs/reconciliation/. The inventory contains current Rust source, manifests and any other executable or code-related files in the three component trees, not copied into the archive. Every original tree remains accessible on the unchanged main and must remain unchanged by the PR.

| Existing repository path | Git blob | Bytes |
|---|---|---:|
| `rust/crates/common/COMMON-DESIGN.md` | `20b75c7e5d886b8e054936f8b787249acbd42aaf` | 80,677 |
| `rust/crates/common/Cargo.toml` | `e18af7884027933ae32f74721af173324037c3f8` | 314 |
| `rust/crates/common/actuarial/ACTUARIAL-DESIGN.md` | `123943ac36d3c75931b5ebe23c74d00effa22137` | 135,179 |
| `rust/crates/common/calendar/CALENDAR-DESIGN.md` | `94e7f702d5e14c2a68409efc01699015f4f31e11` | 112,335 |
| `rust/crates/common/classification/CLASSIFICATION-DESIGN.md` | `b56c73111d55faf0e16dea4d5e64b85ee1e7723e` | 105,975 |
| `rust/crates/common/commodities/COMMODITIES-DESIGN.md` | `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f` | 110,002 |
| `rust/crates/common/contracts/CONTRACTS-DESIGN.md` | `295e61934bf3f6b7f895f89fda4acac56a06d970` | 138,115 |
| `rust/crates/common/currency/CURRENCY-DESIGN.md` | `5182f7e3b4c568b4928582775f023bce7c8ae712` | 67,734 |
| `rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md` | `20cd9052b778ea455d540bd00769872ce47399e0` | 122,042 |
| `rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md` | `e72ed406ace20b4fbe4012841a8c694b2fe944f4` | 102,159 |
| `rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md` | `aaf25aab10e376d01c374a42d373fae98a836e86` | 119,868 |
| `rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md` | `027a0a043adc0c03874e80f8c0e63d54b5bc2bbc` | 94,195 |
| `rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md` | `0d6c56d878649ac717061b1866a3c49567cf1ccf` | 111,966 |
| `rust/crates/common/market_data/MARKET-DATA-DESIGN.md` | `bae53cddb130fea9e866167b79fc828ba6ac73ac` | 134,444 |
| `rust/crates/common/src/clock.rs` | `2858d2374a63c5dc1ac3c868957adfd5762f9af5` | 1,744 |
| `rust/crates/common/src/currencies.rs` | `13388348dddf5744e8a45cab3c223aea784210bc` | 5,504 |
| `rust/crates/common/src/dates.rs` | `c6a2e8b74659c24ef1981631cfe21b09d854d615` | 11,777 |
| `rust/crates/common/src/document_money.rs` | `fabb46fc940676e3b61a220314d82361ecbcc5a0` | 1,923 |
| `rust/crates/common/src/fx.rs` | `dfbb3fe43bbfae3bdbb6e67eb42d1edc1b658b18` | 16,162 |
| `rust/crates/common/src/hash.rs` | `d594ca880ce8314235789b428afc40426067b420` | 4,833 |
| `rust/crates/common/src/ids.rs` | `15163aa4bfbf170f18c5845733a2be5b1c3f4512` | 2,383 |
| `rust/crates/common/src/iso_currencies.rs` | `c16034b4a11abc8c199742f77ce7c98422919e23` | 19,551 |
| `rust/crates/common/src/ledger.rs` | `59a910da33250918945d6c4d50e9ce5c8f9facb4` | 4,848 |
| `rust/crates/common/src/lib.rs` | `73ad8040a697df04af553b24bb660f5b624d1a4a` | 3,728 |
| `rust/crates/common/src/money.rs` | `26ce98e6c0dde373f2e631422e5a35ef0e399f94` | 24,489 |
| `rust/crates/common/src/normal.rs` | `659c69aa78b9b26481d995fbf38203db360ca914` | 5,004 |
| `rust/crates/common/src/numbers.rs` | `527a3822d8574b88cd0b90a815371336839bcd29` | 1,413 |
| `rust/crates/common/standards/STANDARDS-DESIGN.md` | `15f8923e25d4163a8f2c3c89e8f33e550484bbed` | 122,538 |
| `rust/crates/common/statistics/STATISTICS-DESIGN.md` | `d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3` | 145,247 |
| `rust/crates/common/tests/secret.rs` | `fe46cd7d5f4b073683826a7a809c7a98eaf5602a` | 2,080 |
| `rust/crates/common/units/UNITS-DESIGN.md` | `9d90742eb0d3b764136a062c43311490ec6462e2` | 105,842 |
| `rust/crates/common/valuation/VALUATION-DESIGN.md` | `3b1e0352940bf0e44552fb998ffdd1cf564eca36` | 141,510 |
| `rust/crates/kernel/ledger-core/.gitignore` | `df611ec85c89c9abd96c136dc70deee8a2cd05f8` | 21 |
| `rust/crates/kernel/ledger-core/Cargo.lock` | `b3b4f7be5dff527a3159ab254535c540dfc35d1c` | 8,590 |
| `rust/crates/kernel/ledger-core/Cargo.toml` | `eabaaa41ba14f10beef819f654a9e4c51fde949e` | 464 |
| `rust/crates/kernel/ledger-core/LEDGER-DESIGN.md` | `4bea505c8c096a97584d41667e71b28d9d6495eb` | 89,341 |
| `rust/crates/kernel/ledger-core/src/analytics.rs` | `b298b8de2ad222e08d1151b7982ad1ecffc96e92` | 38,121 |
| `rust/crates/kernel/ledger-core/src/double_entry.rs` | `16c54f9c3e16f6af4c693f9d31a2503030928714` | 10,381 |
| `rust/crates/kernel/ledger-core/src/hash_chain.rs` | `af6e101fc01bb67ca67d6980dae0ba59e1bd15f2` | 11,156 |
| `rust/crates/kernel/ledger-core/src/lib.rs` | `cb8a40c66fbf9e23f024b88a51705eb0456ffba2` | 1,296 |
| `rust/crates/kernel/ledger-core/src/reversal.rs` | `88b7bf2d04fd341db02e9782c07f6d00bb86bd7a` | 9,832 |
| `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` | `45404e67b84fb97a78f2ea72f032278400e48935` | 58,517 |
| `rust/crates/domains/accounting/Cargo.toml` | `ac214b7dd128e38e4a80ebd50d1a0de68f15b3e1` | 704 |
| `rust/crates/domains/accounting/assets/accounting-standards.json` | `1dfb0d3deb2859b3f62a5c95454cfd7fc843b4b5` | 15,954 |
| `rust/crates/domains/accounting/src/accruals.rs` | `7ab40d83ff61a2f4c4705271742092f341391c69` | 77,463 |
| `rust/crates/domains/accounting/src/aged_payables.rs` | `3fef8e2e869429c3f90879d161bd04042d398a0d` | 23,406 |
| `rust/crates/domains/accounting/src/aged_receivables.rs` | `481609d9dd466a7333b7026d89965cd94612cc61` | 27,391 |
| `rust/crates/domains/accounting/src/ageing.rs` | `82d502fa6899e2e6645a6b677322f131e90ca148` | 4,232 |
| `rust/crates/domains/accounting/src/bad_debts.rs` | `6869405c70bf1771731079bb436f81eea6e2c6ec` | 12,701 |
| `rust/crates/domains/accounting/src/balance_sheet.rs` | `5fcb0906191387b70830a61a4b7bcedce502d8b7` | 11,520 |
| `rust/crates/domains/accounting/src/bank_reconciliation.rs` | `eb83d71b98381be1e63e58aeea4a8fe6acb7a002` | 22,954 |
| `rust/crates/domains/accounting/src/bookkeeping.rs` | `983a9285e96cae8dc042f0d7b786034143fca058` | 45,983 |
| `rust/crates/domains/accounting/src/cash_flow.rs` | `b5dc9f0871c5f64dc31e134ab3bf1403dcb8df5f` | 12,786 |
| `rust/crates/domains/accounting/src/cash_flow_schedule.rs` | `a72949d9a81225838ed6cc4fc8b383d80999034c` | 9,644 |
| `rust/crates/domains/accounting/src/cashbook.rs` | `8e98c1e6add281662bbd5816cf65f3da6ed21677` | 46,844 |
| `rust/crates/domains/accounting/src/chart.rs` | `89dd720a678bd1a762a932e4afd01690a7390c31` | 21,715 |
| `rust/crates/domains/accounting/src/company_accounting.rs` | `f56f0f93defb59bef11e718227414676a5c76279` | 42,303 |
| `rust/crates/domains/accounting/src/departments.rs` | `2a63eb1888a7938d9a2ace7de585a711fdcc91dc` | 48,192 |
| `rust/crates/domains/accounting/src/depreciation.rs` | `8ec58c8f229b71fc9bf9186a4fcfa673663b2f91` | 29,335 |
| `rust/crates/domains/accounting/src/document_currency.rs` | `4a0b0007dbbc04595fa753aba4e47c830df93bc1` | 9,517 |
| `rust/crates/domains/accounting/src/doubtful_debts.rs` | `61092bbbf86621edebf48b774bf6c572edd73ea6` | 16,414 |
| `rust/crates/domains/accounting/src/exchange.rs` | `e42bd492c01c6bf26602139aa5dbd83784e7f7ba` | 8,468 |
| `rust/crates/domains/accounting/src/expenses.rs` | `d46245b83ebf2a4e02fbe2fba8c5577abea58852` | 27,174 |
| `rust/crates/domains/accounting/src/facts.rs` | `a695b39eb030e78d169dd4c7f938b6527d2e79a0` | 36,363 |
| `rust/crates/domains/accounting/src/find.rs` | `de1be055ecc52582b15f1f61e20f5b059b2568fe` | 10,168 |
| `rust/crates/domains/accounting/src/fund_accounting.rs` | `afdd0ac5ca8f77311c256ca206e3696d047d07b0` | 10,733 |
| `rust/crates/domains/accounting/src/fx_balances.rs` | `f9ec91124a9f9b964202d11c5eba707de0c0cf45` | 17,354 |
| `rust/crates/domains/accounting/src/fx_revaluation.rs` | `52a5324e518c0c23271a96daf960485a351a7658` | 11,374 |
| `rust/crates/domains/accounting/src/fx_settlement.rs` | `c68fd16c731f9fb9084ce776e5283556419a0714` | 20,852 |
| `rust/crates/domains/accounting/src/ifrs_reports.rs` | `8d871d6b026b1c41d8b7bef19c02a15997f175ee` | 10,932 |
| `rust/crates/domains/accounting/src/intercompany.rs` | `e5a940b09b6e7def22565f1cef7a34a643f8a1a7` | 11,950 |
| `rust/crates/domains/accounting/src/ledger_book.rs` | `b731637df0705af6ef46e90deb17a36e310a53f0` | 134,226 |
| `rust/crates/domains/accounting/src/lib.rs` | `9ced1b51e9b70aa22997e1c3e1d716e12a691cce` | 6,576 |
| `rust/crates/domains/accounting/src/measures.rs` | `dc3b7145293f51943be5b280100db4183e46ec63` | 38,162 |
| `rust/crates/domains/accounting/src/opening_balances.rs` | `14bc686177f32611d599052182b4cf9d92708632` | 22,890 |
| `rust/crates/domains/accounting/src/payroll.rs` | `077e60047c87a447f5d664bfcf186f88b59ad704` | 26,235 |
| `rust/crates/domains/accounting/src/periods.rs` | `2d2afa96bc81e0bc0dd7dd28d484d383a4c75fe3` | 20,823 |
| `rust/crates/domains/accounting/src/progress.rs` | `2897593088cd6ecdf41b3c31551d45945e927a63` | 22,329 |
| `rust/crates/domains/accounting/src/revenue_recognition.rs` | `a32435b6e21d9f6351c3a9052b122ceaac45dd79` | 26,047 |
| `rust/crates/domains/accounting/src/standards.rs` | `e9d3c383d375815a9db61c4bd7807cfec0b557d6` | 32,553 |
| `rust/crates/domains/accounting/src/stock_adjustments.rs` | `fa4a512e67644b91d6e5783b4fa53255cbba3dcf` | 14,784 |
| `rust/crates/domains/accounting/src/subsidiary_journals.rs` | `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0` | 110,505 |
| `rust/crates/domains/accounting/src/suspense.rs` | `ef766f769d4ace2c3a6f911a79f99992d46dc68f` | 26,094 |
| `rust/crates/domains/accounting/src/tax.rs` | `62479f069a132fc60c5c02c1f303a3ba22b73c78` | 11,350 |
| `rust/crates/domains/accounting/src/tax_ledger.rs` | `6dd7bab7151b1687656b7060d1582df4a88effe6` | 31,215 |
| `rust/crates/domains/accounting/src/taxes.rs` | `d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d` | 50,731 |
| `rust/crates/domains/accounting/src/trading_account.rs` | `06721c1c7279e54b3affa0a2e18608cbfcef2a8e` | 7,535 |
| `rust/crates/domains/accounting/src/year_end_close.rs` | `647de253e1163580812aed6d39754cbb8cb97703` | 20,885 |

Pinned component-tree file count: 88. The docs/architecture inventory contains 97 blobs; no proposed import path overlaps it. No new canonical contract, feature withdrawal, dependency edge or file admission is implied.

## Acceptance gates before merging the documentation PR

1. Confirm destination is absent at the approved base, or compare any newly existing destination entries and stop on conflicts.
2. Verify all archive manifest hashes and every candidate/evidence blob after publication. Compare full PR changed-file inventory through a paginated listing or exact tree receipts; a truncated compare response is insufficient.
3. Confirm every added path is below docs/reconciliation/ and no existing file changed or disappeared. Recheck the pinned component-tree identities if the base advances.
4. Review preserved originals and candidates as separate evidence, and require explicit semantic sign-off before replacing any canonical design. No runtime implementation or execution claim follows from design archival.
5. Run applicable repository CI; no Rust tests were executed during this audit. Freeze 3/8; implementation 0/7; 487 canonical contracts, 37 candidate paths, ten pending amendments and 312 open G3 routes unchanged.

## Future work

Begin requirement-level original-to-candidate reconciliation using the archived originals and the source-backed B430 error-interface record. Prioritize exact Money, currency/units, time, resource and conversion contracts; preserve every requirement until its disposition is verified, approved and tested. Do not remove legacy behavior or add unratified ownership in this archival work.
