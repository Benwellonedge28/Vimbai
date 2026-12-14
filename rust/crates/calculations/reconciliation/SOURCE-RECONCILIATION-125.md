

## Revision 125 — targeted source reconciliation

Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Eight files retrieved through EOF; selected formula lines reviewed, not exhaustive semantic verification. No implementation or tests. Preserve all interfaces until canonical API and consumer migration verified.

### group_accounting

- `group_accounting/src/buyout.rs` (blob `899b7e12e6f901c11c2db666f02c70ca5bb1530c`): Duplicate buyout/goodwill with Equity Payroll; zero total share requires typed validation.
- `group_accounting/src/combination.rs` (blob `bc794d3c822b38c0acc8dc7467bdc75df08c947e`): Acquisition and goodwill recognition overlap business_combination; Accounting owns recognition.
- `group_accounting/src/divestiture.rs` (blob `a18593b54ffcfd17229055ae062825c8f0015641`): Separate disposal arithmetic from Accounting treatment; preserve wire compatibility.
- `group_accounting/src/partnership.rs` (blob `90f90965c26fdcfa97085e52c1286d58759eb005`): Zero sum shares defaults to equal weights; require supplied agreement and exact allocation.

### ifrs

- `ifrs/src/lease_management.rs` (blob `78deda27cdf28e680d18e591bdd06f357d2246e3`): Fixed 20% liability allocation and 70% payment principal; missing/invalid amounts become zero. Delegate schedule arithmetic to Financial Math and Calendar; Accounting owns recognition. Fixture opening 10000, periodic rate .01, payment 1000: interest 100, principal 900, closing 9100.

### reporting

- `reporting/src/annual.rs` (blob `39ab84c48f379dfe73038054a694714a259632ae`): Annual report construction belongs to Reporting.
- `reporting/src/documents.rs` (blob `1a19d03fa390860bda89553f746a5072b5e8e886`): Document generation belongs to Documents; numeric parsing fallback and line tax arithmetic require typed inputs and supplied tax rules.
- `reporting/src/esg.rs` (blob `527897415fcb92c24903603d7bf4cb9d391a6e22`): Missing observations and targets default to zero; require explicit units and missingness.

Retrieval: Group Accounting 7/11, IFRS 3/9, Reporting 5/10; overall 93/179. Findings closed 0/300. Common, Domains and Ledger Core unchanged.
