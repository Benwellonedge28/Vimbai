# Batch 193 — Consumer manifest qualification (01)

Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. All 19 retrieved manifests declare `vimbai_common = { path = "../../common" }`. These are manifest facts, not source import or runtime evidence. 44 of 63 lockfile consumer records remain for manifest matching.

## kernel/ledger-core

Manifest: `rust/crates/kernel/ledger-core/Cargo.toml`; Git blob `eabaaa41ba14f10beef819f654a9e4c51fde949e`. Direct Common path declaration confirmed.

Proposed migration review: Money identity, journal validation, hash compatibility; preserve lib and cdylib ABI. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## kernel/ledger-services

Manifest: `rust/crates/kernel/ledger-services/Cargo.toml`; Git blob `56d31edc94151502351a4557e4448be5054122cd`. Direct Common path declaration confirmed.

Proposed migration review: Posting and reconciliation; preserve store and kernel boundaries. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## domains/accounting

Manifest: `rust/crates/domains/accounting/Cargo.toml`; Git blob `ac214b7dd128e38e4a80ebd50d1a0de68f15b3e1`. Direct Common path declaration confirmed.

Proposed migration review: Recognition and statement policies; reconcile exact amounts and historical reports. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/advisory

Manifest: `rust/crates/calculations/advisory/Cargo.toml`; Git blob `a81b4dfd477d794d1c04b9bd1313d8a68815dbae`. Direct Common path declaration confirmed.

Proposed migration review: Contract and treasury analysis; qualify assumptions. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/assurance

Manifest: `rust/crates/calculations/assurance/Cargo.toml`; Git blob `b63915989bc775b3e4aad88dea32e141a5675ac1`. Direct Common path declaration confirmed.

Proposed migration review: Independent evidence; avoid self-validating oracle. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/budgeting

Manifest: `rust/crates/calculations/budgeting/Cargo.toml`; Git blob `19dfe4e6197178d057866d7b08c37acc5d9ed606`. Direct Common path declaration confirmed.

Proposed migration review: Scenario and cash budget arithmetic; conserve totals. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/capital_valuation

Manifest: `rust/crates/calculations/capital_valuation/Cargo.toml`; Git blob `2e4f6634f33cd740f14833cea74bf337d402c723`. Direct Common path declaration confirmed.

Proposed migration review: NPV and IRR; qualify multiple roots and discount conventions. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/cost_accounting

Manifest: `rust/crates/calculations/cost_accounting/Cargo.toml`; Git blob `241fdc7426734daad051e89a2eeca2d2a2c97dd9`. Direct Common path declaration confirmed.

Proposed migration review: Cost allocation; qualify capital valuation dependency and residuals. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/equity_payroll

Manifest: `rust/crates/calculations/equity_payroll/Cargo.toml`; Git blob `a26c44a252215a097019dcf8a05a51e3d74c31c4`. Direct Common path declaration confirmed.

Proposed migration review: Appropriation and pension calculations; preserve signed amounts. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/group_accounting

Manifest: `rust/crates/calculations/group_accounting/Cargo.toml`; Git blob `40cb097e96aed4967c50181779f71a9f3b820407`. Direct Common path declaration confirmed.

Proposed migration review: Consolidation and goodwill; verify order-sensitive output. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/ifrs

Manifest: `rust/crates/calculations/ifrs/Cargo.toml`; Git blob `5e045d5365d38ea2b6918a244b5d45c16d57232d`. Direct Common path declaration confirmed.

Proposed migration review: Standards editions and accounting policy separation. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/market_risk

Manifest: `rust/crates/calculations/market_risk/Cargo.toml`; Git blob `0525bdd7b8566feb20ac4637ad0aecd2a19e1396`. Direct Common path declaration confirmed.

Proposed migration review: Option boundaries and statistical uncertainty. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/performance_measures

Manifest: `rust/crates/calculations/performance_measures/Cargo.toml`; Git blob `253eaf947d5cb764085ad416b3fe3bc6d2affe0a`. Direct Common path declaration confirmed.

Proposed migration review: Inventory valuation and FX; preserve evidence and ordering. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/ratios_statements

Manifest: `rust/crates/calculations/ratios_statements/Cargo.toml`; Git blob `e63b9e05396c26561486e6a0296731a5953d9c2c`. Direct Common path declaration confirmed.

Proposed migration review: Undefined ratios and statement reconciliation. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/reporting

Manifest: `rust/crates/calculations/reporting/Cargo.toml`; Git blob `04fc993501caed9689565606ba1917abea3d1318`. Direct Common path declaration confirmed.

Proposed migration review: Preserve caller line order; qualify exact indexmap pin and toolchain. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/tax

Manifest: `rust/crates/calculations/tax/Cargo.toml`; Git blob `61e1858eade89e659456248b9ad21fa3f713ba5c`. Direct Common path declaration confirmed.

Proposed migration review: Tax policy remains consumer-owned; explicit rounding. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/tax_reporting

Manifest: `rust/crates/calculations/tax_reporting/Cargo.toml`; Git blob `888d99c57a3312d021b8d43ad4988ab056b009ea`. Direct Common path declaration confirmed.

Proposed migration review: Reporting dependency; preserve historical tax outputs. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/treasury_fx

Manifest: `rust/crates/calculations/treasury_fx/Cargo.toml`; Git blob `86cf823783766e181dfa69ca27abcf9dd431722e`. Direct Common path declaration confirmed.

Proposed migration review: Direct BigDecimal dependency; exact FX and model boundaries. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## calculations/variance

Manifest: `rust/crates/calculations/variance/Cargo.toml`; Git blob `a4efac10080107be0be603c959d781fff144cdde`. Direct Common path declaration confirmed.

Proposed migration review: Signed variances; preserve favorable/adverse consumer policy. This is a review target based on package description, not a verified import. Inventory actual source imports and reexports, feature/target conditions and public type exposure; bind each to canonical FC contracts; compile baseline and candidate, compare historical fixtures, record command and log digest. Reject cutover on unexplained output differences or missing evidence. Status: manifest inspected; source and execution pending.

## Cross-consumer constraints

Ledger Core declares lib/cdylib and sha2/hex; do not replace kernel hashing or change ABI by implication. Ledger Services declares Ledger Core and Store; Accounting declares both kernel packages and Store. Cost Accounting declares Capital Valuation; Tax Reporting declares Reporting. Treasury FX directly declares workspace bigdecimal. Reporting pins indexmap =2.7.1 with serde and explicitly enables serde_json preserve_order; its comment cites Cargo 1.81 in an older wheel image. Lockfile format 4 and current toolchain compatibility require actual verification, not inference from the comment. Group Accounting, Market Risk, Performance Measures and Tax Reporting also declare indexmap 2.7.1 (non-exact requirement). No feature resolution or import inventory executed. No reverse Common dependencies admitted.
