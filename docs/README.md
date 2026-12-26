# Vimbai documentation

Where to read what. The repository is the source of truth; this index exists so nobody has to guess which
document is current. It is checked rather than trusted: `cargo run -p xtask -- docs` fails if a document under `docs/` is
missing from here, if a path named here does not exist, if a command named here is not a command `xtask` has, or if the
domain-page count beside it disagrees with `domains/`. Across the whole of `docs/`, a decision cited by its file name and a
workflow it names by file also have to exist, because a dead reference is a reader's next click. `cargo run -p xtask -- safety` (or `make safety`) holds the two standing rules that the deleted Python suite used to check:
every crate root forbids unsafe code - integration test crates included, because each one is its own crate - no real `unsafe`
block anywhere, and no Python in the repository.

A page that names the test proving one of its claims is checked against the file it names: that test has to be defined there.

## Start here

- `ROADMAP.md` - what is being built, in what order, and what proves each step is finished. The working plan.
- `Vimbai_Design_Document_V1.5.md` - the product and functional design the platform is built to.

## Decisions (binding)

`decisions/` holds ADRs. These are normative: code that contradicts one is a defect, or the ADR is amended in the same
pull request.

| ADR | Decision |
| --- | --- |
| 001 | Language policy: Safe Rust backend, Go gateway, Flutter client, no Python |
| 002 | `kernel/ledger-core` is the sole posting authority; domains orchestrate |
| 003 | One crate per business domain, and the five recorded divergences from the proposed tree |
| 004 | API versioning and the conventions clients can rely on |
| 005 | Vimbai Pay is not built |
| 006 | The developer platform is deferred, with its trigger conditions |
| 007 | One system of record (Postgres) with SQLite on a device, and the tool that moves the data off it |
| 008 | Crate directory names are not renamed for cosmetic consistency |
| 009 | The kernel's reading half reads the store; the posting authority stays store-free |
| 010 | An organisation is the tenant, a Book belongs to one, and one rule decides who may open it |
| 011 | A schema change is a numbered step, recorded, in both stores |
| 012 | A Book is kept in one money; exchange differences are reported, never absorbed |
| 013 | A Book is autonomous: an entry flows to the reports, and a report is a view over any window |
| 014 | Nothing business-specific is code - a Book's measures and labels are its own data |
| 015 | A ledger is created when a posting needs it, and control accounts are never invented |
| 016 | A rule's step reaches the engine, and a Book opens with the clock's work already done |
| 017 | A measure is a row in the Book, built from six sources and checked against the Book's own chart |
| 018 | An account is found by its purpose, not by its name |

## Architecture

- `architecture/comprehensive-system-design.md` - proposed master architectural specification v2.0.0, Draft — Stage 1; subject to existing binding decisions and further verification.
- `architecture/overview.md` - **start here.** The platform as built: one engine, what each binary may and may not do,
  the crate families, how money is carried, where the tree differs from the design document and why.
- `architecture/system-boundaries.md` - what each layer owns, and where one part stops and the next begins.
- `architecture/dependency-rules.md` - the rules between crates, the one tolerated dependency, and the gate behind them.
  `cargo run -p xtask -- boundaries` applies them; a test fails if this page and the code disagree.
- `architecture/DUPLICATION.md` - historical audit of the duplicated maths in the Python estate, kept because it explains
  why several calculators have one home today. Not maintained.
- `architecture/RUST-CRATE-LAYOUT.md` - historical snapshot of the crate layout. The current boundaries are ADR-003.
- `architecture/design-readiness-register.md` - which designs can be implemented, what is missing, and the decisions that
  block the rest.
- `flutter-structure.md` - the app's feature-first layout, and the gate that keeps files from drifting back into layer
  folders.

## Proposed design work packages

- `architecture/design-reading-order.md` - dependency order, review decisions, and links to each package.
- `architecture/book-policy-gate.md` - Enforce the boundary between Book policy and engine logic.
- `architecture/posting-account-resolution.md` - Resolve the account a posting needs.
- `architecture/book-access-and-navigation.md` - Open the right Book and show actions the caller can use.
- `domains/financial-report-completeness.md` - Produce complete reconciliation and ageing reports.
- `architecture/portable-book-recovery.md` - Restore a Book with unsynced work after device failure.
- `architecture/android-pilot-release.md` - Build, distribute and verify the Android pilot.
- `architecture/commercial-subscriptions.md` - Grant one Vimbai subscription across Android, Windows and web.
- `architecture/referral-awards.md` - Record referral awards and partner commissions.
- `architecture/design-continuation-order.md` - reading order and dependencies for packages 09–14.
- `architecture/windows-offline-release.md` - Ship an offline Windows build with the local accounting engine.
- `domains/accounting-policy-evidence.md` - Version accounting standards and preserve evidence for each report.
- `domains/jurisdiction-tax-rule-versions.md` - Use explicitly approved tax rules for each jurisdiction and effective date.
- `domains/statement-import-and-replay.md` - Import a bank statement with a reviewable receipt.
- `domains/government-budget-control-pilot.md` - Approve and account for one department’s budget commitments.
- `architecture/partner-event-delivery.md` - Deliver one partner event safely after the integration trigger.
- `architecture/design-work-packages-15-20.md` - reading order and dependencies for packages 15–20.
- `domains/business-document-evidence.md` - Keep business documents as verifiable evidence.
- `architecture/book-sync-at-scale.md` - Sync a large Book with bounded reads and durable receipts.
- `domains/foreign-currency-settlement.md` - Settle foreign invoices and bills from their recorded carrying amounts.
- `domains/cross-book-consolidation.md` - Consolidate authorised Books with evidence for every adjustment.
- `architecture/verified-store-cutover.md` - Move a deployment store and prove the destination is complete.
- `architecture/hosted-and-self-hosted-release.md` - Release one reproducible web and self-hosted deployment.
- `architecture/period-reopening.md` - Preserve an intentional month reopening across automation retries (package 21).

## Operations

- `LOCAL-RUNTIME.md` - **clone to running.** The on-device runtime: one binary, one data directory, the engine and the
  gateway's rules in one process. Start here if you want something running before reading anything else.
- `WORKER.md` - the scheduled-automation worker: the schedule a rule carries, and how a run happens exactly once.
- `operations/RUNBOOK.md` - **when something is broken.** Nothing running, store unreachable, a migration refused
  because the database was written by a newer build, scheduled rules not firing, and which layer a status code came from.
  Every setting it names is checked against the settings the source reads.
- `SYNC.md` - the sync server: what a device pushes, what a refusal looks like, and why losing an update has to be asked for.
- `DEVELOPER_GUIDE.md` - working on the codebase day to day.
- `routes-snapshot.json` - the published address set, generated by `cargo run -p xtask -- routes` from the engine's
  routes plus each service's last published list, and held current by a test, so it is a diff rather than a fossil.

## Domains

`domains/` documents each business domain as built: what it owns, the services and gateway prefixes it answers on, and
what it deliberately does not own. The directory contains 32 pages, including proposed work packages.
The command `cargo run -p xtask -- domains` fails if a routed service has no page, if a page names a service or crate
the catalogue does not have, or if a page leaves out one of its own prefixes.

`domains/payments.md` states POS till support only, and that Vimbai Pay is not built, per ADR-005.

## Migration

- `migration/migration-status.md` - **complete.** What moved, how each retiring service was held to its published
  addresses, and the five outcomes that are decisions rather than leftovers.
- `migration/MIGRATION-MAP.md`, `migration/MIGRATION-MANIFEST.md`, `migration/RUST-MIGRATION-BACKLOG.md` - snapshots from
  while it was running. Kept as history, not maintained. The live inventory is `catalog/services/catalog.yaml`; the live gate is
  `cargo run -p xtask -- gateway`.

## Compliance

- `compliance/financial-integrity.md` - the integrity properties the ledger holds, each one naming the test that proves it.

## Not written yet, and why

Who to call: the runbook says what is wrong and what to do about it, but an escalation path is a fact about an
organisation rather than about this repository. Compliance detail beyond financial integrity. Anything belonging to Vimbai Pay or the developer platform, which are out of scope by ADR-005 and
ADR-006.


## Cumulative design checkpoint

- [Batch 386 continuation checkpoint](design/coverage/batch-386.md) indexes the source-grounded storage, wire and access-control supplements.
- [Cumulative design index](design/DESIGN.md) describes the design overlay and its coverage registries.


- [Batch 387 continuation](design/coverage/batch-387.md) records tenancy, access-policy and sync specifications, with readiness tracked per work package.


- [Batch 388 continuation](design/coverage/batch-388.md) records confirmed tenancy decisions and client/server synchronization readiness.

### Design reference directories

- `design/components/apps/flutter/lib/features/books/data/`
- `design/components/apps/flutter/lib/features/organisations/data/`
- `design/components/apps/flutter/test/features/books/`
- `design/components/contracts/openapi/v1/domains/`
- `design/components/gateway/go/middleware/`
- `design/components/rust/`
- `design/components/rust/apps/api-server/src/`
- `design/components/rust/apps/local-runtime/src/`
- `design/components/rust/apps/store-move/src/`
- `design/components/rust/apps/sync-server/src/`
- `design/components/rust/crates/adapters/database/`
- `design/components/rust/crates/adapters/database/src/`
- `design/components/rust/crates/adapters/database/tests/`
- `design/components/rust/crates/adapters/database/tests/conformance/`
- `design/components/rust/crates/adapters/gateway/`
- `design/components/rust/crates/adapters/gateway/src/`
- `design/components/rust/crates/adapters/wire/src/`
- `design/components/rust/crates/common/`
- `design/components/rust/crates/common/src/`
- `design/components/rust/crates/domains/security/src/`
- `design/components/rust/crates/platform/access-control/abac/`
- `design/components/rust/crates/platform/access-control/abac/src/`
- `design/components/rust/crates/platform/access-control/rbac/`
- `design/components/rust/crates/platform/access-control/rbac/src/`
- `design/components/rust/crates/platform/identity/`
- `design/components/rust/crates/platform/identity/src/`
- `design/components/rust/crates/platform/offline-sync/src/`
- `design/components/rust/crates/platform/tenancy/`
- `design/components/rust/crates/platform/tenancy/src/`
- `design/mandates/`
- `design/rust/crates/platform/identity/`
- `design/rust/crates/platform/identity/src/`
- `design/security/identity/`
- `design/security/threat-modelling/`
- `design/security/zero-trust/`
- `design/sync/`


## Master architectural reconciliation — preserved design evidence

The reconciliation archive is review evidence, not a replacement for binding architectural decisions or existing implementation. Original designs remain authoritative where previously designated; candidate designs require separate semantic reconciliation and approval before adoption.

- `reconciliation/BASELINE-FEATURE-PRESERVATION-AUDIT.md`
- `reconciliation/MASTER-ARCHITECTURAL-RECONCILIATION.md`
- `reconciliation/accounting/rust/crates/domains/accounting/assurance/INDEPENDENT-RECONCILIATION-BOUNDARY.md`
- `reconciliation/baseline-evidence/rust/crates/common/COMMON-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/calendar/CALENDAR-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/classification/CLASSIFICATION-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/commodities/COMMODITIES-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/contracts/CONTRACTS-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/currency/CURRENCY-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md`
- `reconciliation/baseline-evidence/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/market_data/MARKET-DATA-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/standards/STANDARDS-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/statistics/STATISTICS-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/units/UNITS-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/common/valuation/VALUATION-DESIGN.md`
- `reconciliation/baseline-evidence/rust/crates/kernel/ledger-core/LEDGER-DESIGN.md`
- `reconciliation/common/rust/crates/common/COMMON-DESIGN.md`
- `reconciliation/common/rust/crates/common/actuarial/ACTUARIAL-DESIGN.md`
- `reconciliation/common/rust/crates/common/actuarial/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-AUTHORITATIVE-COMMON-CONTRACT-BINDING.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COLLECTIVE-CONSUMER-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-01.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-02.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-03.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-04.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-05.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-COMMON-SOURCE-QUALIFICATION-06.md`
- `reconciliation/common/rust/crates/common/assurance/ACCOUNTING-CONSUMER-CORRECTIVE-SPECIFICATIONS.md`
- `reconciliation/common/rust/crates/common/assurance/ACTUARIAL-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/ADR-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/ARCHITECTURAL-CLOSURE-GAP-REASSESSMENT.md`
- `reconciliation/common/rust/crates/common/assurance/BASELINE-CONTINUITY.md`
- `reconciliation/common/rust/crates/common/assurance/BUILD-RELEASE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-01.md`
- `reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-02.md`
- `reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-03.md`
- `reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-04.md`
- `reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-05.md`
- `reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-06.md`
- `reconciliation/common/rust/crates/common/assurance/CALENDAR-ORIGINAL-RECOVERY-07.md`
- `reconciliation/common/rust/crates/common/assurance/CANDIDATE-DEPENDENCY-ADMISSION-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/CANONICAL-DEPENDENCY-GRAPH-REASSESSMENT.md`
- `reconciliation/common/rust/crates/common/assurance/CANONICAL-IDENTITY-EVIDENCE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/CANONICAL-INTERFACE-BINDING.md`
- `reconciliation/common/rust/crates/common/assurance/CANONICAL-PACKAGE-ALLOCATION.md`
- `reconciliation/common/rust/crates/common/assurance/CANONICAL-TYPE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/CLASSIFICATION-CROSSWALK-INTERFACE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/CLASSIFICATION-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-ARCHITECTURAL-CLOSURE-ASSESSMENT.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-AUTHORITATIVE-TYPE-BINDING.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-COMMON-VERIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-CONSISTENCY-DECISION-REGISTER.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-CONSUMER-IDENTITY-SOURCE-INVENTORY.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-CONSUMER-MIGRATION-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-CONSUMER-MIGRATION-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-IMPLEMENTATION-HANDOVER.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-IMPLEMENTATION-SEQUENCING.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-INTERFACE-DEPENDENCY-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-PREREQUISITE-CLOSURE-REASSESSMENT.md`
- `reconciliation/common/rust/crates/common/assurance/COLLECTIVE-READINESS-REASSESSMENT.md`
- `reconciliation/common/rust/crates/common/assurance/COMMODITIES-CONTEXTUAL-MEASUREMENT-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/COMMODITIES-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ARCHITECTURAL-READINESS-DECISION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-COLLECTIVE-FOUNDATIONAL-IMPLEMENTATION-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-COLLECTIVE-PROVIDER-CONSOLIDATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-COLLECTIVE-SPECIALIST-IMPLEMENTATION-ENTRY.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-01.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-02.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-03.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-04.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-05.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-06.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-07.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-08.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-09.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-10.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-11.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-12.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-13.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-CALL-SITE-QUALIFICATION-14.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-CONSUMER-INDEPENDENCE-CONTRACT.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-D4-READINESS-REASSESSMENT.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-DESIGN-FREEZE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-IDENTITY-HASH-FX-LEGACY-PROJECTION-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-NUMERICAL-IMPLEMENTATION-PREREQUISITE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ONLY-IMPLEMENTATION-ENTRY-CHECKPOINT.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-DESIGN-RECOVERY-INDEX.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-01.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-02.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-03.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-04.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-05.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-06.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-ORIGINAL-MASTER-RECOVERY-07.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-01.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-02.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-03.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-FREEZE-REVIEW-04.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PREREQUISITE-ROUTING-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-DISCOVERY-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-INTERFACE-EVIDENCE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-01.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-02.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-03.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-04.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-SPECIALIST-PROVIDER-SYMBOL-QUALIFICATION-05.md`
- `reconciliation/common/rust/crates/common/assurance/COMMON-TEMPORAL-CURRENCY-REFERENCE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/COMPATIBILITY-ASSEMBLY-SIGNATURE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMPLETE-REPOSITORY-TREE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/COMPOSITE-PREREQUISITE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/CONSOLIDATED-DIRECTORY-ARCHITECTURE.md`
- `reconciliation/common/rust/crates/common/assurance/CONSUMER-COMPATIBILITY-CUTOVER-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/CONSUMER-DEPENDENCY-EVIDENCE.md`
- `reconciliation/common/rust/crates/common/assurance/CONSUMER-MIGRATION.md`
- `reconciliation/common/rust/crates/common/assurance/CONTRACTS-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/CROSS-SPECIALIST-OWNERSHIP-AUDIT.md`
- `reconciliation/common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-01.md`
- `reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-02.md`
- `reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-03.md`
- `reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-04.md`
- `reconciliation/common/rust/crates/common/assurance/CURRENCY-ORIGINAL-RECOVERY-05.md`
- `reconciliation/common/rust/crates/common/assurance/DEPENDENCY-GOVERNANCE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/DEPENDENCY-GRAPH-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/ECONOMIC-EVENTS-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/EXACT-ALLOCATION-CORRECTION.md`
- `reconciliation/common/rust/crates/common/assurance/EXACT-MONEY-CORRECTNESS-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/EXPLICIT-OWNERSHIP-DECISIONS.md`
- `reconciliation/common/rust/crates/common/assurance/FAILURE-RESILIENCE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/FILE-DEPENDENCY-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/FILE-LEVEL-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/FILE-WAVE-TRACEABILITY.md`
- `reconciliation/common/rust/crates/common/assurance/FINANCIAL-INSTRUMENTS-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/FINANCIAL-MATHEMATICAL-INTERFACE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/FINANCIAL-MATHEMATICS-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/FINANCIAL-SEMANTICS-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/FOUNDATIONAL-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/FOUNDATIONAL-INTEGRITY-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/FOUNDATIONAL-SIGNATURE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/G1-NUMERICAL-PACKAGE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/G2-EXACT-MONEY-WIRE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md`
- `reconciliation/common/rust/crates/common/assurance/G4-SPECIALIST-CONFORMANCE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/G5-CONSUMER-COMPATIBILITY-MIGRATION-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md`
- `reconciliation/common/rust/crates/common/assurance/G7-INDEPENDENT-ARCHITECTURAL-ADMISSION.md`
- `reconciliation/common/rust/crates/common/assurance/GENERIC-NUMERICAL-OWNERSHIP-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/IMPLEMENTATION-SEQUENCING-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-ACTUARIAL-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-COMPATIBILITY-ENCODING-CRYPTOGRAPHY-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-01.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-02.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-03.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-04.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-05.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-06.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONSUMER-MANIFEST-QUALIFICATION-07.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-CONTRACT-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-FINAL-FOUNDATIONAL-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-FINANCIAL-MATHEMATICS-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-IDENTITY-TEMPORAL-PREREQUISITE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-INTERNATIONALISATION-COMMODITIES-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-JURISDICTION-CLASSIFICATION-STANDARDS-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-LEGACY-FOUNDATIONAL-VALIDATION-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-MARKET-DATA-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-NUMERICAL-ASSURANCE-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-NUMERICAL-PREREQUISITE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-PORTABLE-CONFORMANCE-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-PREREQUISITE-EVIDENCE-AUDIT.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-QUANTITATIVE-SPECIALIST-CONFORMANCE-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-REMAINING-INSTRUMENT-OCCURRENCE-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-SPECIALIST-REFERENCE-CONFORMANCE-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-SPECIALIST-SEMANTIC-CONFORMANCE-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-STATISTICAL-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INDIVIDUAL-VALUATION-PREREQUISITES.md`
- `reconciliation/common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-SIGNATURE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-OCCURRENCE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/INTERNATIONALISATION-INTERFACE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/INTERNATIONALISATION-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/INTEROPERABILITY-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-AUTHORITY-INTERFACE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-01.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-02.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-03.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-04.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-05.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-06.md`
- `reconciliation/common/rust/crates/common/assurance/JURISDICTION-ORIGINAL-RECOVERY-07.md`
- `reconciliation/common/rust/crates/common/assurance/LEDGER-BOUNDARY-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/LEDGER-CORE-COMMON-SOURCE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/LEDGER-SERVICES-COMMON-SOURCE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/LOSSLESS-WIRE-REPRESENTATION-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/MARKET-DATA-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/MARKET-VALUATION-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/MARKET-VALUATION-INTERFACE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/MODULE-VISIBILITY-EXPORT-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/MONETARY-ARITHMETIC-ALLOCATION-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/MONETARY-CONSUMER-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/MONETARY-WIRE-BOUNDARY-CONTRACT.md`
- `reconciliation/common/rust/crates/common/assurance/MONEY-SOURCE-CORRECTIVE-CONTRACTS.md`
- `reconciliation/common/rust/crates/common/assurance/NUMERICAL-CORRECTNESS-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/NUMERICAL-EXTENSION-ADMISSION-DECISIONS.md`
- `reconciliation/common/rust/crates/common/assurance/NUMERICAL-EXTENSION-CONTRACT-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/NUMERICAL-EXTENSION-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/NUMERICAL-MONETARY-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/NUMERICAL-MONETARY-SIGNATURE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/NUMERICAL-PREREQUISITE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md`
- `reconciliation/common/rust/crates/common/assurance/OBSERVABILITY-DIAGNOSTICS-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md`
- `reconciliation/common/rust/crates/common/assurance/PUBLIC-INTERFACE-CONTRACT.md`
- `reconciliation/common/rust/crates/common/assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/REFERENCE-FOUNDATION-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/REMAINING-PREREQUISITE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/REPOSITORY-BASELINE-IMPLEMENTATION-ENTRY.md`
- `reconciliation/common/rust/crates/common/assurance/REQUIREMENT-TRACEABILITY.md`
- `reconciliation/common/rust/crates/common/assurance/RUST-PUBLIC-INTERFACE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/SCALABILITY-PERFORMANCE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/SECURITY-TRUST-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/SEMANTIC-PREREQUISITE-OWNERSHIP.md`
- `reconciliation/common/rust/crates/common/assurance/SHARED-ERROR-PROPAGATION-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md`
- `reconciliation/common/rust/crates/common/assurance/SIGNED-ALLOCATION-REGRESSION-SPECIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/SOURCE-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/SPECIALIST-ORIGINAL-RECONCILIATION.md`
- `reconciliation/common/rust/crates/common/assurance/STANDARDS-ADOPTION-INTERFACE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/STANDARDS-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/STATISTICAL-ACTUARIAL-INTERFACE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/STATISTICS-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-IMPLEMENTATION-WORK-PACKAGES.md`
- `reconciliation/common/rust/crates/common/assurance/SUPPORTING-ARTIFACT-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/SUPPORTING-INTERFACE-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/TEMPORAL-HISTORICAL-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/TEMPORAL-REFERENCE-PREREQUISITE-CLOSURE.md`
- `reconciliation/common/rust/crates/common/assurance/TESTING-VERIFICATION-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md`
- `reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-01.md`
- `reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-02.md`
- `reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-03.md`
- `reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-04.md`
- `reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-05.md`
- `reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-06.md`
- `reconciliation/common/rust/crates/common/assurance/UNITS-ORIGINAL-RECOVERY-07.md`
- `reconciliation/common/rust/crates/common/assurance/VALUATION-ORIGINAL-CLOSURE-REVIEW.md`
- `reconciliation/common/rust/crates/common/assurance/WORKSPACE-DEPENDENCY-QUALIFICATION.md`
- `reconciliation/common/rust/crates/common/assurance/WORKSPACE-LOCKFILE-CONSUMER-BASELINE.md`
- `reconciliation/common/rust/crates/common/calendar/CALENDAR-DESIGN.md`
- `reconciliation/common/rust/crates/common/calendar/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/classification/CLASSIFICATION-DESIGN.md`
- `reconciliation/common/rust/crates/common/classification/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/commodities/COMMODITIES-DESIGN.md`
- `reconciliation/common/rust/crates/common/commodities/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/conformance/PORTABLE-CONFORMANCE.md`
- `reconciliation/common/rust/crates/common/contracts/CONTRACTS-DESIGN.md`
- `reconciliation/common/rust/crates/common/contracts/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/currency/CURRENCY-DESIGN.md`
- `reconciliation/common/rust/crates/common/currency/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/economic_events/ECONOMIC-EVENTS-DESIGN.md`
- `reconciliation/common/rust/crates/common/economic_events/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md`
- `reconciliation/common/rust/crates/common/financial_instruments/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/financial_math/FINANCIAL-MATH-DESIGN.md`
- `reconciliation/common/rust/crates/common/financial_math/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md`
- `reconciliation/common/rust/crates/common/internationalisation/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md`
- `reconciliation/common/rust/crates/common/jurisdiction/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/market_data/MARKET-DATA-DESIGN.md`
- `reconciliation/common/rust/crates/common/market_data/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/specifications/CANONICAL-ENCODING.md`
- `reconciliation/common/rust/crates/common/specifications/EXACT-NUMERIC-SEMANTICS.md`
- `reconciliation/common/rust/crates/common/specifications/MONETARY-SEMANTICS.md`
- `reconciliation/common/rust/crates/common/specifications/RESOURCE-AND-FAILURE-MODEL.md`
- `reconciliation/common/rust/crates/common/specifications/actuarial/CONTINGENT-PROJECTION-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/actuarial/LIFE-CONTINGENT-MODELS.md`
- `reconciliation/common/rust/crates/common/specifications/calendar/TEMPORAL-CONVENTIONS.md`
- `reconciliation/common/rust/crates/common/specifications/calendar/TEMPORAL-REPLAY-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/classification/CLASSIFICATION-CROSSWALK-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/classification/SCHEME-SEMANTICS.md`
- `reconciliation/common/rust/crates/common/specifications/commodities/REFERENCE-SEMANTICS.md`
- `reconciliation/common/rust/crates/common/specifications/contracts/OBLIGATION-LIFECYCLE-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/contracts/TERM-SEMANTICS.md`
- `reconciliation/common/rust/crates/common/specifications/currency/DENOMINATION-HISTORY-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/currency/IDENTITY-AND-DENOMINATION.md`
- `reconciliation/common/rust/crates/common/specifications/economic_events/OCCURRENCE-EVIDENCE-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/economic_events/OCCURRENCE-SEMANTICS.md`
- `reconciliation/common/rust/crates/common/specifications/financial_instruments/INSTRUMENT-TERMS-AND-SETTLEMENT-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/financial_instruments/PAYOFF-SEMANTICS.md`
- `reconciliation/common/rust/crates/common/specifications/financial_math/FINANCIAL-MODELS.md`
- `reconciliation/common/rust/crates/common/specifications/financial_math/SOLVER-AND-CURVE-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/internationalisation/PRESENTATION-ISOLATION-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/internationalisation/PRESENTATION.md`
- `reconciliation/common/rust/crates/common/specifications/jurisdiction/AUTHORITY-AND-VALIDITY.md`
- `reconciliation/common/rust/crates/common/specifications/jurisdiction/AUTHORITY-CLAIM-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/market_data/MARKET-OBSERVATION-SELECTION-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/market_data/OBSERVATION-PROVENANCE.md`
- `reconciliation/common/rust/crates/common/specifications/standards/EDITION-AND-ADOPTION.md`
- `reconciliation/common/rust/crates/common/specifications/standards/STANDARDS-ADOPTION-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/statistics/ESTIMATION-AND-REPLAY-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/statistics/STATISTICAL-MODELS.md`
- `reconciliation/common/rust/crates/common/specifications/units/CONVERSION-EVIDENCE-CONTRACT.md`
- `reconciliation/common/rust/crates/common/specifications/units/DIMENSIONAL-ALGEBRA.md`
- `reconciliation/common/rust/crates/common/specifications/valuation/MEASUREMENT-MODELS.md`
- `reconciliation/common/rust/crates/common/specifications/valuation/MEASUREMENT-REPRODUCIBILITY-CONTRACT.md`
- `reconciliation/common/rust/crates/common/standards/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/standards/STANDARDS-DESIGN.md`
- `reconciliation/common/rust/crates/common/statistics/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/statistics/STATISTICS-DESIGN.md`
- `reconciliation/common/rust/crates/common/units/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/units/UNITS-DESIGN.md`
- `reconciliation/common/rust/crates/common/valuation/RECONCILIATION-WORKING.md`
- `reconciliation/common/rust/crates/common/valuation/VALUATION-DESIGN.md`
- `reconciliation/kernel/ledger-core/LEDGER-DESIGN.md`
- `reconciliation/kernel/ledger-core/assurance/failure_models/FAILURE-MODEL.md`
- `reconciliation/kernel/ledger-core/assurance/qualification/QUALIFICATION-CRITERIA.md`
- `reconciliation/kernel/ledger-core/assurance/safety_cases/FINANCIAL-SAFETY-CASE.md`
- `reconciliation/kernel/ledger-core/assurance/threat_models/THREAT-MODEL.md`
- `reconciliation/kernel/ledger-core/assurance/traceability/REQUIREMENT-TRACEABILITY.md`
- `reconciliation/kernel/ledger-core/conformance/backend_requirements/BACKEND-REQUIREMENTS.md`
- `reconciliation/kernel/ledger-core/conformance/compatibility/COMPATIBILITY-CONTRACT.md`
- `reconciliation/kernel/ledger-core/conformance/contracts/CONFORMANCE-CONTRACT.md`
- `reconciliation/kernel/ledger-core/conformance/portable_verification/PORTABLE-VERIFICATION.md`
- `reconciliation/kernel/ledger-core/specifications/formal/FINANCIAL-SEMANTICS.md`
- `reconciliation/kernel/ledger-core/specifications/formal/FORMAL-MODEL.md`
- `reconciliation/kernel/ledger-core/specifications/invariants/INVARIANT-CATALOGUE.md`
- `reconciliation/kernel/ledger-core/specifications/mathematical_models/MATHEMATICAL-FOUNDATIONS.md`
- `reconciliation/kernel/ledger-core/specifications/proof_obligations/PROOF-OBLIGATIONS.md`
- `reconciliation/kernel/ledger-core/specifications/protocols/COMMITMENT-PROTOCOL.md`
- `reconciliation/kernel/ledger-core/specifications/state_transitions/STATE-TRANSITIONS.md`


## TRUST workflow and CI design companions

These proposed designs describe implementation and verification without changing the active workflows.

- [trust-ci/dependabot.yml.md](trust-ci/dependabot.yml.md)
- [trust-ci/workflows/WORKFLOWS-DESIGN.md](trust-ci/workflows/WORKFLOWS-DESIGN.md)
- [trust-ci/workflows/cd-production.yml.md](trust-ci/workflows/cd-production.yml.md)
- [trust-ci/workflows/cd-rollback.yml.md](trust-ci/workflows/cd-rollback.yml.md)
- [trust-ci/workflows/cd-staging.yml.md](trust-ci/workflows/cd-staging.yml.md)
- [trust-ci/workflows/ci-main.yml.md](trust-ci/workflows/ci-main.yml.md)
- [trust-ci/workflows/docker-publish.yml.md](trust-ci/workflows/docker-publish.yml.md)
- [trust-ci/workflows/docs/architecture/dependency_graph.md](trust-ci/workflows/docs/architecture/dependency_graph.md)
- [trust-ci/workflows/docs/architecture/execution_model.md](trust-ci/workflows/docs/architecture/execution_model.md)
- [trust-ci/workflows/docs/architecture/overview.md](trust-ci/workflows/docs/architecture/overview.md)
- [trust-ci/workflows/docs/architecture/responsibility_boundaries.md](trust-ci/workflows/docs/architecture/responsibility_boundaries.md)
- [trust-ci/workflows/docs/architecture/reusable_workflows.md](trust-ci/workflows/docs/architecture/reusable_workflows.md)
- [trust-ci/workflows/docs/deployment/canary.md](trust-ci/workflows/docs/deployment/canary.md)
- [trust-ci/workflows/docs/deployment/production.md](trust-ci/workflows/docs/deployment/production.md)
- [trust-ci/workflows/docs/deployment/self_hosted.md](trust-ci/workflows/docs/deployment/self_hosted.md)
- [trust-ci/workflows/docs/deployment/staging.md](trust-ci/workflows/docs/deployment/staging.md)
- [trust-ci/workflows/docs/maintenance/adding_crates.md](trust-ci/workflows/docs/maintenance/adding_crates.md)
- [trust-ci/workflows/docs/maintenance/adding_platforms.md](trust-ci/workflows/docs/maintenance/adding_platforms.md)
- [trust-ci/workflows/docs/maintenance/adding_workflows.md](trust-ci/workflows/docs/maintenance/adding_workflows.md)
- [trust-ci/workflows/docs/maintenance/updating_actions.md](trust-ci/workflows/docs/maintenance/updating_actions.md)
- [trust-ci/workflows/docs/recovery/disaster_recovery.md](trust-ci/workflows/docs/recovery/disaster_recovery.md)
- [trust-ci/workflows/docs/recovery/interrupted_deployment.md](trust-ci/workflows/docs/recovery/interrupted_deployment.md)
- [trust-ci/workflows/docs/recovery/migration_failure.md](trust-ci/workflows/docs/recovery/migration_failure.md)
- [trust-ci/workflows/docs/recovery/rollback.md](trust-ci/workflows/docs/recovery/rollback.md)
- [trust-ci/workflows/docs/releases/candidate.md](trust-ci/workflows/docs/releases/candidate.md)
- [trust-ci/workflows/docs/releases/distribution.md](trust-ci/workflows/docs/releases/distribution.md)
- [trust-ci/workflows/docs/releases/provenance.md](trust-ci/workflows/docs/releases/provenance.md)
- [trust-ci/workflows/docs/releases/retention.md](trust-ci/workflows/docs/releases/retention.md)
- [trust-ci/workflows/docs/releases/signing.md](trust-ci/workflows/docs/releases/signing.md)
- [trust-ci/workflows/docs/runners/hosted.md](trust-ci/workflows/docs/runners/hosted.md)
- [trust-ci/workflows/docs/runners/isolation.md](trust-ci/workflows/docs/runners/isolation.md)
- [trust-ci/workflows/docs/runners/resource_profiles.md](trust-ci/workflows/docs/runners/resource_profiles.md)
- [trust-ci/workflows/docs/runners/self_hosted.md](trust-ci/workflows/docs/runners/self_hosted.md)
- [trust-ci/workflows/docs/security/action_pinning.md](trust-ci/workflows/docs/security/action_pinning.md)
- [trust-ci/workflows/docs/security/permissions.md](trust-ci/workflows/docs/security/permissions.md)
- [trust-ci/workflows/docs/security/secrets.md](trust-ci/workflows/docs/security/secrets.md)
- [trust-ci/workflows/docs/security/supply_chain.md](trust-ci/workflows/docs/security/supply_chain.md)
- [trust-ci/workflows/docs/security/trust_boundaries.md](trust-ci/workflows/docs/security/trust_boundaries.md)
- [trust-ci/workflows/docs/security/vulnerability_policy.md](trust-ci/workflows/docs/security/vulnerability_policy.md)
- [trust-ci/workflows/docs/troubleshooting/build_failure.md](trust-ci/workflows/docs/troubleshooting/build_failure.md)
- [trust-ci/workflows/docs/troubleshooting/deployment_failure.md](trust-ci/workflows/docs/troubleshooting/deployment_failure.md)
- [trust-ci/workflows/docs/troubleshooting/missing_evidence.md](trust-ci/workflows/docs/troubleshooting/missing_evidence.md)
- [trust-ci/workflows/docs/troubleshooting/required_check_pending.md](trust-ci/workflows/docs/troubleshooting/required_check_pending.md)
- [trust-ci/workflows/docs/troubleshooting/workflow_startup_failure.md](trust-ci/workflows/docs/troubleshooting/workflow_startup_failure.md)
- [trust-ci/workflows/docs/verification/evidence_contract.md](trust-ci/workflows/docs/verification/evidence_contract.md)
- [trust-ci/workflows/docs/verification/mandatory_gates.md](trust-ci/workflows/docs/verification/mandatory_gates.md)
- [trust-ci/workflows/docs/verification/readiness_assessment.md](trust-ci/workflows/docs/verification/readiness_assessment.md)
- [trust-ci/workflows/docs/verification/skipped_tests.md](trust-ci/workflows/docs/verification/skipped_tests.md)
- [trust-ci/workflows/docs/workflows/builds/applications.md](trust-ci/workflows/docs/workflows/builds/applications.md)
- [trust-ci/workflows/docs/workflows/builds/containers.md](trust-ci/workflows/docs/workflows/builds/containers.md)
- [trust-ci/workflows/docs/workflows/builds/native.md](trust-ci/workflows/docs/workflows/builds/native.md)
- [trust-ci/workflows/docs/workflows/continuous_integration/flutter.md](trust-ci/workflows/docs/workflows/continuous_integration/flutter.md)
- [trust-ci/workflows/docs/workflows/continuous_integration/go.md](trust-ci/workflows/docs/workflows/continuous_integration/go.md)
- [trust-ci/workflows/docs/workflows/continuous_integration/infrastructure.md](trust-ci/workflows/docs/workflows/continuous_integration/infrastructure.md)
- [trust-ci/workflows/docs/workflows/continuous_integration/rust.md](trust-ci/workflows/docs/workflows/continuous_integration/rust.md)
- [trust-ci/workflows/docs/workflows/financial_verification/accounting.md](trust-ci/workflows/docs/workflows/financial_verification/accounting.md)
- [trust-ci/workflows/docs/workflows/financial_verification/databases.md](trust-ci/workflows/docs/workflows/financial_verification/databases.md)
- [trust-ci/workflows/docs/workflows/financial_verification/ledger.md](trust-ci/workflows/docs/workflows/financial_verification/ledger.md)
- [trust-ci/workflows/docs/workflows/financial_verification/synchronisation.md](trust-ci/workflows/docs/workflows/financial_verification/synchronisation.md)
- [trust-ci/workflows/docs/workflows/maintenance/dependencies.md](trust-ci/workflows/docs/workflows/maintenance/dependencies.md)
- [trust-ci/workflows/docs/workflows/maintenance/registry.md](trust-ci/workflows/docs/workflows/maintenance/registry.md)
- [trust-ci/workflows/docs/workflows/maintenance/repository.md](trust-ci/workflows/docs/workflows/maintenance/repository.md)
- [trust-ci/workflows/documentation-import.yml.md](trust-ci/workflows/documentation-import.yml.md)
- [trust-ci/workflows/iac-validate.yml.md](trust-ci/workflows/iac-validate.yml.md)
- [trust-ci/workflows/library-ci.yml.md](trust-ci/workflows/library-ci.yml.md)
- [trust-ci/workflows/observability.yml.md](trust-ci/workflows/observability.yml.md)
- [trust-ci/workflows/registry-cleanup.yml.md](trust-ci/workflows/registry-cleanup.yml.md)
- [trust-ci/workflows/release-automation.yml.md](trust-ci/workflows/release-automation.yml.md)
- [trust-ci/workflows/repo-management.yml.md](trust-ci/workflows/repo-management.yml.md)
- [trust-ci/workflows/security-scan.yml.md](trust-ci/workflows/security-scan.yml.md)
