# Version accounting standards and preserve evidence for each report

Source baseline `2df3a7685b1109756fad0cca4d7b648b25790bdb`. Depends on the Book policy and access rules in 01 and 03. Applies ADR-002, ADR-012 and ADR-013.

## Existing behavior

`rust/crates/domains/accounting/src/standards.rs` lists standards, stores account mappings and policies, and supports a compliance check. In `run_compliance_check`, a requirement without supplied evidence starts as pass, and previous rows are deleted before new rows are written. `rust/apps/api-server/src/accounting_standards.rs` publishes the standards surface. `rust/crates/domains/accounting/src/ifrs_reports.rs` holds reports, notes and approvals. `rust/apps/api-server/tests/accounting_standards_http.rs` covers the existing HTTP contract.

## Reporting policy and read path

Represent each approved standard as an immutable policy version with an issuing body, edition, source provenance, effective interval and an explicit requirement inventory. Store versioned Book assignments and mapping records that a Book can override only through an authorized and recorded effective-dated action. An organisation default can propose a policy for its Books. Each report pins the actual version and mappings used by that Book. Detect overlapping assignments and unmapped accounts explicitly. Derive financial figures from the functional-currency ledger and apply presentation translation as a read projection. Use `rust/crates/domains/accounting/src/ledger_book.rs` to read balances and source entry IDs, preserving exact money and traceability.

Make each check run append-only and include run ID, Book, period, policy edition, source report revision and an evidence digest. Report pass, fail, not assessed and not applicable as separate states. A missing evidence record becomes not assessed. Treat a user attestation as evidence attributed to that user and distinguish it from an engine-verified check. Approval records a named reviewer and exact report revision; a mapping or input change creates a new revision. A published export names the framework, version, exclusions, results and whether it was approved. Do not label a catalogue entry as supported coverage until a checked fixture validates the requirements claimed.

## Legacy data and operator messages

Keep existing configuration IDs and map them to an explicitly labelled legacy version at migration. Bind past reports to their recorded figures and observed evidence. Preserve legacy check rows as historical where recoverable. Their missing evidence must not be inferred or selectively upgraded to verified. New reports show “This line needs a mapping under the selected policy” and link to the Book’s mapping screen. A failed write leaves the previous policy configuration usable. Preserve current standards list and read routes through their existing contracts.

## Acceptance tests

- `missing_evidence_is_not_assessed` exercises the same endpoint with an empty validation list and a mixed list.
- `replacing_a_policy_keeps_the_previous_approved_report_reproducible` checks reports before and after the effective date.
- `unmapped_accounts_are_visible_and_block_approval` prevents a balanced but incomplete presentation from being signed off.
- `translated_report_drills_back_to_the_same_functional_postings` verifies the ADR-012 boundary.
- Done when an independent accounting reviewer approves the first named reporting profile against an agreed fixture and every claimed requirement is linked to evidence.

## As built, 2027-01-02

Part of this package is built. `run_compliance_check` in `rust/crates/domains/accounting/src/standards.rs` no longer starts a requirement as passed: one with no evidence is `not_assessed`, a supplied result is `pass`, `fail`, `warning`, `not_applicable` or `not_assessed` (an older client's `passed` is read as pass or fail, and any other status is refused by name), and it is marked `attested` by the person who supplied it, never engine-verified. Each run is kept under its own `run_id` with a digest of its checks; earlier runs are no longer deleted, and rows written before this stay as they were. `missing_evidence_is_not_assessed` in `rust/apps/api-server/tests/accounting_standards_http.rs` runs with an empty and a mixed list.

Policies are now kept as editions. `create_policy` in `standards.rs` writes a new numbered edition that names the one it follows, and earlier editions stay as they were. The listing still shows the newest edition of each area, `policy_for_area` answers the edition in force on `as_of` when asked, and `policy_editions` (`GET /accounting-standards/organizations/{id}/policies/{area}/editions`) lists them all.

`prepare_report` in `ifrs_reports.rs` (`POST /ifrs-reporting/reports/prepare`) builds a report from the ledger rather than from figures sent in. Each line adds up the posted lines of the accounts the Book maps to it as at the reporting date, and keeps the ids of the entries behind it. The report pins the policy edition in force for each area and a digest of the mappings it used, and a report for the same date prepared again is a new revision that names the one it follows. An account with postings and no mapping is listed with "This line needs a mapping under the selected policy", and `approve_report` refuses such a report. A prepared report's approval names its reviewer and the exact revision reviewed. A presentation currency and rate add a translated amount to each line as a reading only, and `drill_back` (`GET /ifrs-reporting/reports/{id}/lines/{line}`) names the same functional entries for the translated report as for the untranslated one.

Tests: `a_new_policy_is_a_new_edition_and_the_old_one_stays` in `standards.rs`; `unmapped_accounts_are_visible_and_block_approval`, `replacing_a_policy_keeps_the_previous_approved_report_reproducible` and `translated_report_drills_back_to_the_same_functional_postings` in `ifrs_reports.rs`, and the first and last again over HTTP in `rust/apps/api-server/tests/accounting_standards_http.rs`.

`export_report` (`GET /ifrs-reporting/reports/{id}/export`) publishes a prepared report with its framework, policy editions, mapping digest, lines, exclusions, the results of one named compliance run (attested results counted as such) and whether, by whom and at which revision it was approved. It states coverage as not validated by a checked fixture. `an_export_names_its_framework_results_and_approval` and `an_approved_report_exports_its_framework_and_reviewer` test it.

Still to build: a checked fixture for each requirement a reporting profile claims. The package is done only when an independent accounting reviewer approves the first named reporting profile against an agreed fixture, which is for the owner to arrange.
