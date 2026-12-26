# Accounting Common source qualification — Part IV (Batch 206)

Pinned commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Eight files retrieved; selected lexical references only.

## fx_settlement.rs

Path: `rust/crates/domains/accounting/src/fx_settlement.rs`

Git blob: `c68fd16c731f9fb9084ce776e5283556419a0714`. Source lines: 13,72,365.

Observed: Money; fx::difference; empty share fallback.

Proposed contract and acceptance: Preserve sign orientation and exact allocation; qualify empty share before mutation.

Status: open; no Rust execution or migration.

## ifrs_reports.rs

Path: `rust/crates/domains/accounting/src/ifrs_reports.rs`

Git blob: `8d871d6b026b1c41d8b7bef19c02a15997f175ee`. Source lines: 36,102,161.

Observed: No explicit Common reference in selected scan.

Proposed contract and acceptance: Keep report approval and notes in Accounting; qualify indirect dependencies.

Status: open; no Rust execution or migration.

## intercompany.rs

Path: `rust/crates/domains/accounting/src/intercompany.rs`

Git blob: `e5a940b09b6e7def22565f1cef7a34a643f8a1a7`. Source lines: 61,118,165.

Observed: No explicit Common reference in selected scan.

Proposed contract and acceptance: Keep matching and eliminations in Accounting; test exact matched amounts.

Status: open; no Rust execution or migration.

## ledger_book.rs

Path: `rust/crates/domains/accounting/src/ledger_book.rs`

Git blob: `39d21eade66c26826f81fd86b96bd7571226064a`. Source lines: 46,400,663,952,1117,1257,1506,1566,1612,1721.

Observed: Money; posting and reporting interfaces.

Proposed contract and acceptance: Preserve exact balances and reporting as of committed evidence; Ledger Core retains invariants.

Status: open; no Rust execution or migration.

## measures.rs

Path: `rust/crates/domains/accounting/src/measures.rs`

Git blob: `dc3b7145293f51943be5b280100db4183e46ec63`. Source lines: 28,136,144,344,350.

Observed: Money; day_of; parse errors converted to zero.

Proposed contract and acceptance: Reject malformed measure inputs or mark incomplete; test genuine zero separately.

Status: open; no Rust execution or migration.

## opening_balances.rs

Path: `rust/crates/domains/accounting/src/opening_balances.rs`

Git blob: `14bc686177f32611d599052182b4cf9d92708632`. Source lines: 26,252,253.

Observed: Money; day_of and date_of.

Proposed contract and acceptance: Validate civil date roundtrip and exact opening amounts.

Status: open; no Rust execution or migration.

## payroll.rs

Path: `rust/crates/domains/accounting/src/payroll.rs`

Git blob: `077e60047c87a447f5d664bfcf186f88b59ad704`. Source lines: 33,219,351.

Observed: Money; payroll posting interfaces.

Proposed contract and acceptance: Preserve exact signed payroll amounts; payroll policy remains domain-owned.

Status: open; no Rust execution or migration.

## periods.rs

Path: `rust/crates/domains/accounting/src/periods.rs`

Git blob: `61b139fd466daac47ae3f3a6169bc26082529a26`. Source lines: 22,85,164,217,231.

Observed: Public re-export dates::month_of.

Proposed contract and acceptance: Preserve public signature and invalid-date semantics; closing policy remains Accounting.

Status: open; no Rust execution or migration.

## Collective boundary

Common owns exact Money, generic FX arithmetic, allocation and civil dates. Accounting owns recognition, settlement, report approval, consolidation, payroll posting and period policy. Ledger Core retains posting invariants. Reports must be available from committed evidence without mandatory period closure; this is a target, not verified behaviour. Preserve month_of public re-export and historical semantics. Test forty-digit amounts, one-quantum differences, signed FX, malformed measures, empty allocations and leap dates before cutover. No reverse dependency or new package admission.
