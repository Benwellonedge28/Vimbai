# Accounting — consolidated master design (revision 101)

Status: proposed normative consolidation, not D4 certification. Baseline commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`; original master blob `45404e67b84fb97a78f2ea72f032278400e48935`. This is a synthesis, not a byte-for-byte copy of the original. The original section crosswalks 098–100 and all earlier design evidence remain required inputs. No source changes are authorised by this document alone.

## 1. Mandate and precedence
One safe Rust accounting engine for any authorised consumer, independent of consumer identity, deployment, industry, book type and framework. Continuous accounting without mandatory period closure. Preserve original capabilities unless explicitly corrected or migrated with evidence. This master controls conflicting earlier proposals; upstream authoritative contracts control their own boundaries. Unresolved conflicts block the affected capability.

## 2. Authority and dependencies
Accounting owns recognition, derecognition, classification, measurement policy, financial treatment, accounting schedules, posting intent, statement semantics, consolidation, correction decisions and accounting compliance evaluation. Common owns shared primitives, canonical facts, calendar, currency, valuation and reusable numerical methods. Calculations may supply only admitted unique pure cross-domain compositions after equivalence review. No blanket dependency or copied algorithm. Regulatory supplies applicable requirements; domain owners supply operational facts. Ledger Core validates exact effects, invariants and commitments; Ledger Services resolves accounts, retrieves snapshots, matches and orchestrates evidence. Established execution path submits validated operations; adapters atomically commit and supply durable evidence. Security and access control enforce authorisation; Runtime owns execution and resource coordination; Reporting owns delivery and presentation. No reverse consumer dependency, second ledger, payment execution, independent operational register or duplicate matching engine. Missing upstream capability is a blocker, not permission to duplicate. Common and Calculations design documents only are used in this reconciliation.

## 3. Neutral contracts and lifecycle
Use existing canonical fact references, scope, effective and knowledge times, typed quantities, evidence and policy revisions. Validate authenticity, completeness, applicability and authorisation. Unknown schemas and missing evidence produce explicit unsupported, pending or indeterminate outcomes. Stable recognition identity distinguishes an economic occurrence from a retry, correction or alternative framework. Equivalent retries resolve the original outcome before reevaluation; conflicting reuse fails. Evaluate, prepare, authorise, submit through established execution, resolve receipt, report. Only verified durable receipt bound to intent establishes posted status. Timeout is unknown, not failure; no new identity to retry uncertain commitment. Corrections link original effects and preserve history. Provisional and simulated effects never masquerade as committed.

## 4. Principles, policies and frameworks
Executable recognition criteria, faithful representation, relevance, materiality, prudence, substance, comparability, going concern, accrual/cash/modified bases, measurement basis, offsetting, disclosures and estimates. Versioned effective-dated policies, applicability, precedence, inheritance, exceptions, approval, transition and historical replay. Frameworks include IFRS, IFRS for SMEs, IPSAS, national and special-purpose requirements; use licensed authoritative references, no unsupported compliance claims. Parallel frameworks isolate scope and policy and prevent double counting. Compliance outcomes distinguish satisfied, failed, not applicable, not evaluated, insufficient evidence and judgement required.

## 5. Financial treatment coverage
- Chart policy: effective account roles, hierarchies, templates, mappings, lifecycle and historical protection; delegate ledger identity and posting eligibility. No arbitrary depth, cycle-safe traversal.
- Bookkeeping: compound and noncash facts, cash receipts/payments/transfers, adjustments, opening balances, suspense and correction intents. Subsidiary journals are classifications/views, not independent truth.
- Accruals, prepayments, deferred income: effective schedules, allocation, reversals, catch-up and interim adjustments explicitly separated from posted results.
- Revenue: contract combination/modification, obligations, variable consideration, allocation policy, point-in-time/over-time, principal-agent, refunds, warranties, contract assets/liabilities and receivables. Atomic recognition identity and ledger outcome.
- Receivables/payables: recognised obligations, settlements, advances, credits, ageing, impairment, allowances, write-offs and recoveries. Authoritative obligation identity, currency and evidence; no payment execution.
- Cash: cash/equivalents classification, petty cash, transfers, reconciliation correction treatment. Ledger Services matches; no direct posted edits.
- Assets: capitalisation, components, useful life/residual value policy, depreciation/amortisation, impairment, revaluation and derecognition; delegate algorithms and operational register. Fully depreciated is not disposed.
- Inventory: acquisition/conversion cost recognition, cost assignment policy, net realisable value, write-downs/reversals, cost of sales, losses and returns; consume physical facts and costing results.
- Expenses/cost: capital versus revenue, reimbursement, recognised allocation, dimensions, cost/profit centres and variance interpretation; operational costing remains external.
- FX: transaction, functional and presentation currencies; applicable rate evidence, monetary/nonmonetary treatment, revaluation, settlement, translation, realised/unrealised and OCI/P&L policy. No default rate or universal precision.
- Tax/payroll: consume authoritative statutory determinations and payroll results; recognise recoverability, current/deferred tax, deductions, contributions, benefits, obligations and settlement; no statutory rate engine or employee administration.
- Equity: contributions, drawings, issuance, premium, repurchase, distributions, reserves, retained earnings; ownership registry external.
- Fund/public sector: restrictions, endowments, grants, appropriations, commitments, encumbrances, nonexchange revenue and transfers; not general budgeting.
- Consolidation: control assessment, scope, ownership interests, policy/date alignment, reciprocal eliminations, unrealised profit, acquisition accounting, goodwill, NCI, equity method, foreign operations and control changes. Never modify independent books to consolidate.
- Specialised: leases, financial instruments, provisions, borrowing costs, employee benefits, agriculture, hyperinflation, insurance, pensions, extractive activities, environmental obligations, digital assets, joint arrangements and Islamic finance. Accounting owns treatment, not valuation/actuarial algorithms or operational facts. Unsupported treatment is explicit.
- Project/product/contract/programme/fund/grant/service/department/branch/segment/responsibility/intercompany/joint venture/activity/lifecycle/portfolio/value chain/environmental/social/management perspectives use shared recognition and dimensions; no industry-specific engine.

## 6. Continuous, temporal and distributed accounting
Separate economic, recognition, effective, recording, knowledge and reporting times. Point-in-time positions and interval flows; historical as-known and corrected views. Formal close protects approved results, not a prerequisite for reporting. Configurable fiscal intervals, adjustments, reopening, closing intents and carry-forward. Report from one authoritative snapshot or explicitly disclose older/partial data; never mix revisions silently. Interim schedules and forecasts are labelled. Offline local provisional status is not global finality. Federation and sovereignty use authorised scope and evidence; delegate replication, consensus and transport. Recovery resolves original operation identity; no independent infrastructure recovery engine.

## 7. Statements and measures
Financial position, profit/loss, comprehensive income, direct/indirect cash flow, equity movements, trading account, trial balance views, disclosures and comparatives. Reconcile to authoritative ledger evidence; distinguish accounting semantics from rendering. Measures use versioned typed definitions and stable dependencies, arbitrary acyclic depth, deterministic evaluation, explicit undefined/missing/partial states and historical retirement. Search and progress use authorised paginated views; draft counts distinct from posted results. No silent zero, fabricated completeness, mixed currency totals or fixed universal precision.

## 8. Governance, extensibility and resources
Accounting defines business approval requirements, materiality controls and evidence requirements; authoritative security enforces access. All producers follow identical integrity gates. Validated extensions for treatments, policies, statements and frameworks cannot bypass mandatory controls. New consumer needs no engine change. Explicit resource budgets, pagination, streaming, cancellation, resumability, bounded memory, deterministic parallelism, isolation and rebuildable derived state; no arbitrary business ceilings. Standard assets respect licensing and provenance. Reuse upstream schemas; only accounting-specific contracts are defined here.

## 9. Implementation architecture and migration
The proposed architecture and file contracts in docs/reconciliation are controlling candidates, not existing APIs. Retain all 44 existing source paths until function-level disposition, caller migration and regression evidence. Original detailed directory proposals are capability inventory, not automatic file creation. One owner per capability. See TARGET-IMPLEMENTATION-ARCHITECTURE.md, FEATURE-PRESERVATION-MIGRATION-MATRIX.md, FILE-CONTRACTS-* and crosswalks 098–100. Additional treatment files require unique accounting responsibility and individual contracts before approval. No file deletion or compatibility break based on filename alone.

## 10. Acceptance and sequencing
First verify contiguous source coverage, callers and declared dependency contracts; resolve defects and freeze neutral interfaces; implement shared recognition/policy/execution, then continuous reporting and specialised treatments; migrate incrementally with rollback and historical evidence. Verify exact money, atomicity, consistency, isolation, durability, immutability, determinism, idempotency, traceability, recovery, security, offline and distributed conformance. Unit, integration, property, concurrency, failure injection, performance and cross-backend tests must execute. Every file contract specifies ownership, exclusions, inputs/outputs, dependencies, invariants, errors, security, resource and recovery behaviour, compatibility, tests and freeze criteria. D4 remains blocked by incomplete function/caller mapping, upstream contract verification, final file allocation and unexecuted tests. No production readiness claim.


## Batch 102
Subordinate profile calculation ownership, illustrative profile status and stable recognition identity reconciled. See docs/reconciliation/SUBORDINATE-CONTRACT-RECONCILIATION-102.md and FILE-ALLOCATION-GATES-102.md. Remaining clause and caller verification open.


Revision 103: 31 project, product and distributed design contracts receive controlling scope-specific reconciliation. See PERSPECTIVE-CONTRACT-RECONCILIATION-103.md and PERSPECTIVE-REGRESSION-FIXTURES-103.md. Twelve additional unexecuted scenarios. No upstream changes.

## Batch 105
Six operational contracts refined; see docs/reconciliation/OPERATIONAL-CONTRACT-RECONCILIATION-105.md and OPERATIONAL-REGRESSION-FIXTURES-105.md under the accounting crate. Twelve unexecuted scenarios added. Proposed allocations require caller and upstream interface verification.


Revision 106: security, recovery, scalability, automation, incremental accounting and efficiency contracts strengthened. See docs/reconciliation/RESILIENCE-CONTRACT-RECONCILIATION-106.md and RESILIENCE-REGRESSION-FIXTURES-106.md. Six paired acceptance scenarios; execution pending.


Batch 107: proposed 18 specialised treatment files and one export-only module under src/treatments/. See docs/reconciliation/SPECIALISED-TREATMENT-FILE-CONTRACTS-107.md and TREATMENT-MIGRATION-GATES-107.md. Existing legacy paths retained pending function and caller verification.

## Batch 108
Fifteen proposed statement, policy, perspective and execution file contracts and fifteen unexecuted migration scenarios added. See docs/reconciliation/STATEMENT-POLICY-EXECUTION-FILE-CONTRACTS-108.md and STATEMENT-POLICY-MIGRATION-GATES-108.md. Existing shared authorities remain controlling; no upstream changes or new Rust implementation.

## Batch 109 lifecycle and correction allocations

- `src/engine/lifecycle.rs`: Decision transition eligibility.
- `src/engine/correction_decision.rs`: Error versus estimate versus policy change classification.
- `src/temporal/restatement.rs`: Historical comparative restatement semantics.
- `src/policy/subsequent_events.rs`: Adjusting versus non-adjusting event decision.
- `src/policy/going_concern.rs`: Accounting basis selection.
- `src/compatibility/cutover.rs`: Accounting migration eligibility.

See LIFECYCLE-CORRECTION-FILE-CONTRACTS-109.md and IMPLEMENTATION-ASSETS-CUTOVER-109.md for proposed assets, tests and cutover gates.


## Batch 110 — consolidated allocation and sequencing
See `CONSOLIDATED-FILE-INVENTORY-110.md` and `IMPLEMENTATION-DEPENDENCY-ORDER-110.md` in reconciliation documentation. Policy revision is decision evidence, not a discriminator for initial recognition uniqueness. Existing source paths remain until caller and cutover gates pass.


## Revision 142 — implementation handoff
See `docs/reconciliation/FINAL-IMPLEMENTATION-HANDOFF-142.md` and `docs/reconciliation/UNIVERSAL-INTERFACE-ACCEPTANCE-142.md` under the Accounting crate. Staged implementation planning may proceed; outstanding evidence gates remain mandatory. No D4 certification.


---

## Original repository design - preserved source appendix

The following original design is retained byte-for-byte for feature preservation and traceability. The reconciled master above and revision 142 handoff control conflicts; no original feature is silently removed. Historical statements remain evidence, not current implementation claims.

Worked for 25s

### Vimbai Accounting — Comprehensive System Design

Objective: Production-grade, universal, continuous accounting infrastructure.

The accounting crate must become Vimbai's authoritative accounting-domain engine, capable of serving individuals, households, businesses, financial institutions, nonprofit organisations, governments and international organisations without requiring separate accounting engines for each category.

It must expand the existing implementation rather than introduce a competing accounting crate, and must not duplicate the responsibilities of `ledger-core` or other crates.

### 1\. Repository discovery

I accessed the actual Vimbai repository through the Mukandara Repository Manager.

| Property                | Verified value                                 |
| ----------------------- | ---------------------------------------------- |
| Repository              | Benwellonedge28/Vimbai                         |
| Commit                  | eab5e732e9ac188c60499f9ece125d0e23717c7d       |
| Existing crate          | rust/crates/domains/accounting/                |
| Directory entries       | 48                                             |
| Architecture approach   | Expand and restructure existing implementation |
| Target                  | Production readiness                           |
| Implementation language | Safe Rust                                      |

The existing crate contains substantial implementations covering bookkeeping, accruals, financial statements, taxation, foreign currency, revenue recognition, depreciation, reconciliation, subsidiary journals, company accounting, fund accounting and other accounting functions.

The requirements recovered from the ACCOUNT discussion include:

* Continuous accounting without waiting for month-end or year-end.

* Financial statements available for arbitrary dates and times.

* End-to-end transaction processing.

* Universal accounting principles and configurable accounting standards.

* Scalability without arbitrary hardcoded limits.

* Correctness, resilience, concurrency and security.

* Clear separation between accounting-domain decisions and ledger integrity.

* Expansion of existing functionality rather than unnecessary replacement.

The recovered discussion also identifies previous concerns about truncated ledger queries, non-atomic revenue recognition and insufficient compliance evidence. These require verification against the pinned repository revision before being treated as current defects.

### 2\. Fundamental architectural mandate

Vimbai Accounting shall implement continuous, event-driven, policy-governed accounting, rather than accounting that depends on periodic batch processing.

A financial period is a reporting and governance boundary. It must not be a prerequisite for calculating financial results.

Once a transaction is successfully committed, all affected accounting information must become available through a consistent ledger revision.

Where approvals, evidence, exchange rates or other required information are missing, Vimbai must explicitly indicate that the transaction remains pending. It must never silently treat an incomplete transaction as posted.

### 3\. Ownership and separation of responsibilities

The accounting crate must determine what a transaction means financially, while ledger-core determines whether the resulting financial recording satisfies ledger integrity requirements.

| Component                      | Authoritative responsibility                                                             |
| ------------------------------ | ---------------------------------------------------------------------------------------- |
| Accounting                     | Accounting principles, recognition, measurement, classification and financial statements |
| Ledger-core                    | Double-entry invariants, journal integrity, canonical commitments and posting validation |
| Database infrastructure        | Durable storage, database transactions, isolation and recovery                           |
| Security                       | Authentication, authorisation, security policies and cryptographic services              |
| Inventory domain               | Physical quantities, inventory movements and operational stock records                   |
| Payroll domain, where provided | Employee records, remuneration and payroll operations                                    |
| Tax services, where provided   | Jurisdiction-specific tax determination and regulatory operations                        |
| Analytics                      | General financial analysis, forecasting and analytical infrastructure                    |
| Intelligence                   | Recommendations, intelligent assistance and inference                                    |
| Multimodal                     | Document extraction, OCR and evidence capture                                            |
| Synchronisation                | Replication, transport and distributed synchronisation                                   |
| Monetisation                   | Subscription and feature entitlements                                                    |
| Accounting                     | Financial treatment of information received from these components                        |

The neighbouring component responsibilities above are architectural boundaries, not a claim that every corresponding crate has been verified at the current commit.

### 3.1 Accounting must own

* Accounting principles and policy interpretation.

* Chart of accounts and financial account classification.

* Accounting treatment of economic events.

* Recognition and derecognition.

* Measurement and remeasurement.

* Accounting schedules.

* Posting-intent generation.

* Financial statement semantics.

* Accounting reconciliation.

* Consolidation and elimination accounting.

* Accounting period governance.

* Accounting compliance evaluation.

* Financial disclosures and explanatory notes.

### 3.2 Accounting must not own

Database engines, cryptographic algorithms, authentication systems, network protocols, payment processing, general-purpose AI engines, physical inventory management, independent ledger implementations or duplicated monetary arithmetic primitives.

### 4\. Existing repository structure

The following structure was verified directly against the repository tree.

```text
rust/crates/domains/accounting/
├── Cargo.toml
├── assets/
│   └── accounting-standards.json
└── src/
    ├── lib.rs
    ├── accruals.rs
    ├── aged_payables.rs
    ├── aged_receivables.rs
    ├── ageing.rs
    ├── bad_debts.rs
    ├── balance_sheet.rs
    ├── bank_reconciliation.rs
    ├── bookkeeping.rs
    ├── cash_flow.rs
    ├── cash_flow_schedule.rs
    ├── cashbook.rs
    ├── chart.rs
    ├── company_accounting.rs
    ├── departments.rs
    ├── depreciation.rs
    ├── document_currency.rs
    ├── doubtful_debts.rs
    ├── exchange.rs
    ├── expenses.rs
    ├── facts.rs
    ├── find.rs
    ├── fund_accounting.rs
    ├── fx_balances.rs
    ├── fx_revaluation.rs
    ├── fx_settlement.rs
    ├── ifrs_reports.rs
    ├── intercompany.rs
    ├── ledger_book.rs
    ├── measures.rs
    ├── opening_balances.rs
    ├── payroll.rs
    ├── periods.rs
    ├── progress.rs
    ├── revenue_recognition.rs
    ├── standards.rs
    ├── stock_adjustments.rs
    ├── subsidiary_journals.rs
    ├── suspense.rs
    ├── tax.rs
    ├── tax_ledger.rs
    ├── taxes.rs
    ├── trading_account.rs
    └── year_end_close.rs
```

Several existing files are sufficiently large to justify decomposition into focused modules.

### Selected existing source file sizes

Verified repository blob sizes, decimal KB

ledger_book.rs

119.8 KB

subsidiary_journals.rs

110.5 KB

accruals.rs

77.5 KB

taxes.rs

50.7 KB

departments.rs

48.2 KB

cashbook.rs

46.8 KB

bookkeeping.rs

44.8 KB

company_accounting.rs

42.3 KB

File size alone does not establish poor implementation quality. However, decomposition should improve maintainability, independent testing and responsibility isolation.

### 5\. Proposed expanded directory structure

The following is the target architecture, not a representation of files that already exist.

Existing functionality must be preserved and migrated incrementally, with compatibility maintained until consumers have been reconciled.

### 5.1 Crate foundation

```text
accounting/
├── Cargo.toml
├── README.md
├── DESIGN.md
├── CHANGELOG.md
├── assets/
├── contracts/
├── docs/
├── src/
├── tests/
├── benches/
└── examples/
```

```text
src/
├── lib.rs
├── error.rs
├── foundation/
│   ├── mod.rs
│   ├── context.rs
│   ├── identifiers.rs
│   ├── accounting_basis.rs
│   ├── effective_time.rs
│   ├── reporting_scope.rs
│   ├── policy_reference.rs
│   ├── evidence_reference.rs
│   ├── capabilities.rs
│   └── outcomes.rs
├── contracts/
│   ├── mod.rs
│   ├── commands.rs
│   ├── queries.rs
│   ├── events.rs
│   ├── posting_intent.rs
│   ├── posting_receipt.rs
│   ├── report_snapshot.rs
│   └── compatibility.rs
└── ports/
    ├── mod.rs
    ├── ledger.rs
    ├── persistence.rs
    ├── authorisation.rs
    ├── currency.rs
    ├── evidence.rs
    ├── clock.rs
    ├── resource_budget.rs
    └── domain_events.rs
```

These ports must reuse existing workspace contracts wherever available. They must not introduce competing implementations of shared infrastructure.

### 5.2 Accounting principles

Accounting principles deserve a dedicated first-class directory rather than being scattered across bookkeeping and reporting implementations.

```text
src/principles/
├── mod.rs
├── registry.rs
├── applicability.rs
├── evaluation.rs
├── conflicts.rs
├── precedence.rs
├── evidence.rs
├── conceptual_framework/
│   ├── mod.rs
│   ├── reporting_entity.rs
│   ├── economic_resources.rs
│   ├── obligations.rs
│   ├── equity.rs
│   ├── income.rs
│   └── expenses.rs
├── assumptions/
│   ├── mod.rs
│   ├── going_concern.rs
│   ├── accrual_basis.rs
│   ├── cash_basis.rs
│   ├── economic_entity.rs
│   ├── monetary_unit.rs
│   └── periodicity.rs
├── recognition/
│   ├── mod.rs
│   ├── assets.rs
│   ├── liabilities.rs
│   ├── equity.rs
│   ├── revenue.rs
│   ├── expenses.rs
│   ├── probability.rs
│   └── derecognition.rs
├── measurement/
│   ├── mod.rs
│   ├── historical_cost.rs
│   ├── fair_value.rs
│   ├── amortised_cost.rs
│   ├── present_value.rs
│   ├── current_cost.rs
│   ├── recoverable_amount.rs
│   └── estimation_uncertainty.rs
├── qualitative/
│   ├── mod.rs
│   ├── relevance.rs
│   ├── faithful_representation.rs
│   ├── comparability.rs
│   ├── verifiability.rs
│   ├── timeliness.rs
│   └── understandability.rs
├── conventions/
│   ├── mod.rs
│   ├── materiality.rs
│   ├── consistency.rs
│   ├── prudence.rs
│   ├── substance_over_form.rs
│   ├── expense_attribution.rs
│   └── full_disclosure.rs
└── presentation/
    ├── mod.rs
    ├── aggregation.rs
    ├── offsetting.rs
    ├── classification.rs
    ├── comparative_information.rs
    └── disclosure_requirements.rs
```

Principles must be executable accounting rules where practical, not merely educational text.

For example, `revenue.rs` determines whether revenue recognition criteria are satisfied. `measurement/` determines the applicable amount. The posting workflow converts the resulting accounting decision into a posting intent.

Ledger-core remains responsible for enforcing the underlying journal invariants.

### 5.3 Accounting standards

Expand the existing `standards.rs` and `accounting-standards.json`.

```text
src/standards/
├── mod.rs
├── registry.rs
├── framework.rs
├── applicability.rs
├── effective_dates.rs
├── versioning.rs
├── jurisdiction.rs
├── transitions.rs
├── interpretation.rs
├── requirements.rs
├── compliance/
│   ├── mod.rs
│   ├── evaluator.rs
│   ├── evidence.rs
│   ├── findings.rs
│   ├── exceptions.rs
│   ├── disclosures.rs
│   └── assessment.rs
├── frameworks/
│   ├── mod.rs
│   ├── ifrs/
│   │   ├── mod.rs
│   │   ├── recognition.rs
│   │   ├── measurement.rs
│   │   ├── presentation.rs
│   │   ├── disclosures.rs
│   │   └── transitions.rs
│   ├── ifrs_for_smes/
│   │   ├── mod.rs
│   │   ├── requirements.rs
│   │   └── simplifications.rs
│   ├── ipsas/
│   │   ├── mod.rs
│   │   ├── public_sector.rs
│   │   ├── non_exchange_revenue.rs
│   │   └── presentation.rs
│   ├── national_gaap/
│   │   ├── mod.rs
│   │   ├── registry.rs
│   │   └── local_requirements.rs
│   └── special_purpose/
│       ├── mod.rs
│       ├── cash_basis.rs
│       ├── personal.rs
│       └── contractual.rs
└── validation/
    ├── mod.rs
    ├── completeness.rs
    ├── consistency.rs
    └── rule_conflicts.rs
```

Vimbai must support multiple frameworks without rewriting its accounting engine.

Accounting standards must have version identifiers, effective dates, jurisdictional applicability, transition provisions and verifiable provenance.

Compliance results must distinguish:

| Result                | Meaning                                        |
| --------------------- | ---------------------------------------------- |
| Compliant             | Applicable requirement evaluated and satisfied |
| Noncompliant          | Requirement evaluated and failed               |
| Not applicable        | Requirement does not apply                     |
| Insufficient evidence | Compliance cannot be established               |
| Not evaluated         | Evaluation has not been completed              |
| Requires judgement    | Authorised professional judgement is necessary |

Vimbai must never claim IFRS or IPSAS compliance merely because a report was generated.

### 5.4 Accounting policies

```text
src/policies/
├── mod.rs
├── registry.rs
├── book_policy.rs
├── organisation_policy.rs
├── inheritance.rs
├── resolution.rs
├── validation.rs
├── versioning.rs
├── effective_dates.rs
├── approval_requirements.rs
├── exceptions.rs
├── changes.rs
├── estimates.rs
├── retrospective_application.rs
├── prospective_application.rs
└── defaults.rs
```

Policies determine how applicable standards and accounting principles are applied to a particular Book.

A personal Book must not be forced to use the same accounting complexity as a multinational corporation.

### 5.5 Chart of accounts

Expand `chart.rs`.

```text
src/chart/
├── mod.rs
├── account.rs
├── classification.rs
├── normal_balance.rs
├── hierarchy/
│   ├── mod.rs
│   ├── tree.rs
│   ├── parentage.rs
│   ├── cycle_detection.rs
│   └── aggregation.rs
├── lifecycle/
│   ├── mod.rs
│   ├── creation.rs
│   ├── activation.rs
│   ├── deactivation.rs
│   ├── archival.rs
│   └── deletion_eligibility.rs
├── mappings/
│   ├── mod.rs
│   ├── financial_statements.rs
│   ├── tax.rs
│   ├── consolidation.rs
│   └── external_chart.rs
├── templates/
│   ├── mod.rs
│   ├── registry.rs
│   ├── personal.rs
│   ├── household.rs
│   ├── commercial.rs
│   ├── nonprofit.rs
│   └── public_sector.rs
└── validation/
    ├── mod.rs
    ├── uniqueness.rs
    ├── posting_eligibility.rs
    └── historical_usage.rs
```

Account hierarchies must not have arbitrary fixed depth limits. Traversal must remain cycle-safe and resource-aware.

Accounts referenced by historical transactions must not be destructively deleted.

### 5.6 Economic facts and bookkeeping

Expand `facts.rs` and `bookkeeping.rs`.

```text
src/facts/
├── mod.rs
├── economic_event.rs
├── business_fact.rs
├── source.rs
├── provenance.rs
├── lifecycle.rs
├── validation.rs
├── classification.rs
├── duplicate_detection.rs
├── corrections.rs
└── types/
    ├── mod.rs
    ├── sale.rs
    ├── purchase.rs
    ├── receipt.rs
    ├── payment.rs
    ├── transfer.rs
    ├── adjustment.rs
    ├── obligation.rs
    └── noncash_event.rs

src/bookkeeping/
├── mod.rs
├── transaction.rs
├── workflow.rs
├── accounting_decision.rs
├── classification.rs
├── recognition.rs
├── measurement.rs
├── account_resolution.rs
├── intent_builder.rs
├── validation.rs
├── approvals.rs
├── submission.rs
├── completion.rs
├── corrections.rs
├── pending.rs
└── exceptions.rs
```

A business fact must be traceable through every accounting decision to its final ledger posting.

### 5.7 Accounting journals and ledger integration

Expand `ledger_book.rs` and `subsidiary_journals.rs` without introducing another ledger engine.

```text
src/ledger_book/
├── mod.rs
├── service.rs
├── book_context.rs
├── posting_gateway.rs
├── posting_receipts.rs
├── account_activity.rs
├── balance_queries.rs
├── journal_queries.rs
├── pagination.rs
├── snapshot_queries.rs
├── integrity_status.rs
└── corrections.rs

src/subsidiary_journals/
├── mod.rs
├── registry.rs
├── general_journal.rs
├── sales_journal.rs
├── purchases_journal.rs
├── receipts_journal.rs
├── payments_journal.rs
├── returns_journal.rs
├── adjustment_journal.rs
├── journal_classification.rs
└── reconciliation.rs
```

Subsidiary journals must be accounting classifications or views of authoritative financial records, not competing stores of financial truth.

### 5.8 Continuous accounting

```text
src/continuous/
├── mod.rs
├── coordinator.rs
├── transaction_lifecycle.rs
├── dependency_resolution.rs
├── processing_status.rs
├── commit_observer.rs
├── revision.rs
├── completeness.rs
├── pending_obligations.rs
├── schedules/
│   ├── mod.rs
│   ├── due_accounting.rs
│   ├── accrual_schedule.rs
│   ├── depreciation_schedule.rs
│   ├── revenue_schedule.rs
│   ├── remeasurement_schedule.rs
│   └── catch_up.rs
├── projections/
│   ├── mod.rs
│   ├── coordinator.rs
│   ├── checkpoints.rs
│   ├── invalidation.rs
│   ├── incremental_updates.rs
│   ├── historical_rebuild.rs
│   └── reconciliation.rs
└── consistency/
    ├── mod.rs
    ├── snapshot_alignment.rs
    ├── revision_barriers.rs
    ├── stale_detection.rs
    └── completeness_checks.rs
```

This module is central to the continuous accounting requirement discussed in ACCOUNT.

### Transaction example

A business purchases inventory worth $1,000 on credit and subsequently pays $400.

Illustrative accounting position immediately after each transaction

### Transaction 1 — Inventory purchased

| Account          | Debit  | Credit |
| ---------------- | ------ | ------ |
| Inventory        | $1,000 | —      |
| Accounts payable | —      | $1,000 |

### Transaction 2 — Supplier paid

| Account          | Debit | Credit |
| ---------------- | ----- | ------ |
| Accounts payable | $400  | —      |
| Cash             | —     | $400   |

Inventory increase

### $1,000

Outstanding payable

### $600

Cash movement

### −$400

Net profit impact

### $0

The financial statements, supplier balances, cashbook and applicable accounting schedules must reflect the committed transactions without waiting for the end of the month.

### 5.9 Financial statements and reporting

Expand `balance_sheet.rs`, `cash_flow.rs`, `cash_flow_schedule.rs`, `ifrs_reports.rs` and `trading_account.rs`.

```text
src/reporting/
├── mod.rs
├── request.rs
├── scope.rs
├── snapshot.rs
├── completeness.rs
├── comparatives.rs
├── drill_down.rs
├── provenance.rs
├── presentation_currency.rs
├── statements/
│   ├── mod.rs
│   ├── financial_position/
│   │   ├── mod.rs
│   │   ├── assets.rs
│   │   ├── liabilities.rs
│   │   ├── equity.rs
│   │   └── builder.rs
│   ├── profit_or_loss/
│   │   ├── mod.rs
│   │   ├── revenue.rs
│   │   ├── cost_of_sales.rs
│   │   ├── expenses.rs
│   │   └── builder.rs
│   ├── comprehensive_income/
│   │   ├── mod.rs
│   │   ├── components.rs
│   │   └── builder.rs
│   ├── cash_flow/
│   │   ├── mod.rs
│   │   ├── direct.rs
│   │   ├── indirect.rs
│   │   ├── operating.rs
│   │   ├── investing.rs
│   │   ├── financing.rs
│   │   ├── schedules.rs
│   │   └── reconciliation.rs
│   ├── changes_in_equity/
│   │   ├── mod.rs
│   │   ├── movements.rs
│   │   └── builder.rs
│   └── trading_account/
│       ├── mod.rs
│       ├── gross_profit.rs
│       └── builder.rs
├── trial_balance/
│   ├── mod.rs
│   ├── unadjusted.rs
│   ├── adjusted.rs
│   ├── post_closing.rs
│   └── reconciliation.rs
├── disclosures/
│   ├── mod.rs
│   ├── accounting_policies.rs
│   ├── estimates.rs
│   ├── commitments.rs
│   ├── contingencies.rs
│   ├── related_parties.rs
│   └── subsequent_events.rs
└── validation/
    ├── mod.rs
    ├── cross_statement.rs
    ├── accounting_equation.rs
    ├── cash_reconciliation.rs
    └── disclosure_completeness.rs
```

### Arbitrary reporting intervals

Users must be able to generate financial information for any valid reporting interval.

### Continuous reporting — illustrative interface

MinuteHourDayYear

5 December 2026 · Full day

Revenue

### $12,400

Expenses

### $7,900

Net profit

### $4,500

No period closure required

Demonstration data only; not connected to Vimbai.

Point-in-time statements, such as statements of financial position, must use an as-of timestamp. Flow statements, such as profit or loss, must use a reporting interval.

### 5.10 Temporal accounting

```text
src/temporal/
├── mod.rs
├── economic_time.rs
├── recognition_time.rs
├── posting_time.rs
├── knowledge_time.rs
├── reporting_time.rs
├── effective_intervals.rs
├── historical_queries.rs
├── backdated_events.rs
├── late_arrivals.rs
├── restatements.rs
└── subsequent_events.rs
```

Vimbai must distinguish between when an economic event happened, when it was recognised, when it was recorded and when the system became aware of it.

This enables historical reporting both as originally known and as subsequently corrected.

### 5.11 Accounting periods

Expand `periods.rs` and `year_end_close.rs`.

```text
src/periods/
├── mod.rs
├── calendar.rs
├── fiscal_year.rs
├── custom_period.rs
├── lifecycle.rs
├── status.rs
├── restrictions.rs
├── adjustment_periods.rs
├── reopening.rs
├── close/
│   ├── mod.rs
│   ├── readiness.rs
│   ├── reconciliation.rs
│   ├── pending_transactions.rs
│   ├── outstanding_approvals.rs
│   ├── required_adjustments.rs
│   ├── integrity_requirements.rs
│   └── completion.rs
└── year_end/
    ├── mod.rs
    ├── retained_earnings.rs
    ├── closing_intents.rs
    ├── carry_forward.rs
    ├── opening_validation.rs
    └── completion.rs
```

Closing a period must protect approved historical results, satisfy governance requirements and perform applicable closing accounting.

It must not be necessary for calculating current profit, balances or financial statements.

### 5.12 Accruals, prepayments and deferrals

Expand `accruals.rs`.

```text
src/accruals/
├── mod.rs
├── recognition.rs
├── measurement.rs
├── schedules.rs
├── accrued_income/
│   ├── mod.rs
│   ├── recognition.rs
│   └── settlement.rs
├── accrued_expenses/
│   ├── mod.rs
│   ├── recognition.rs
│   └── settlement.rs
├── prepayments/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── allocation.rs
│   └── amortisation.rs
├── deferred_income/
│   ├── mod.rs
│   ├── recognition.rs
│   └── release.rs
└── lifecycle/
    ├── mod.rs
    ├── adjustments.rs
    ├── reversals.rs
    ├── cancellation.rs
    └── completion.rs
```

Time-dependent accounting must be recognised according to applicable policies and schedules.

Vimbai must not require a separate physical ledger posting every second merely to support minute-by-minute reporting. Where applicable, deterministic schedule calculations can provide explicitly identified interim adjustments until authoritative posting occurs.

### 5.13 Revenue recognition

Expand `revenue_recognition.rs`.

```text
src/revenue_recognition/
├── mod.rs
├── contract.rs
├── contract_combination.rs
├── performance_obligation.rs
├── transaction_price.rs
├── variable_consideration.rs
├── allocation.rs
├── recognition/
│   ├── mod.rs
│   ├── point_in_time.rs
│   ├── over_time.rs
│   ├── progress_measurement.rs
│   └── completion.rs
├── contract_balances/
│   ├── mod.rs
│   ├── contract_assets.rs
│   ├── contract_liabilities.rs
│   └── receivables.rs
├── modifications.rs
├── refunds.rs
├── warranties.rs
├── principal_agent.rs
├── posting.rs
└── disclosures.rs
```

Revenue recognition state and corresponding ledger changes must not become inconsistent because of separate, uncoordinated writes.

### 5.14 Receivables and payables

Expand `aged_receivables.rs`, `aged_payables.rs`, `ageing.rs`, `bad_debts.rs` and `doubtful_debts.rs`.

```text
src/receivables/
├── mod.rs
├── recognition.rs
├── open_items.rs
├── allocations.rs
├── settlements.rs
├── credit_notes.rs
├── ageing.rs
├── impairment/
│   ├── mod.rs
│   ├── expected_credit_loss.rs
│   ├── doubtful_debts.rs
│   ├── allowances.rs
│   ├── write_offs.rs
│   └── recoveries.rs
└── reconciliation.rs

src/payables/
├── mod.rs
├── recognition.rs
├── open_items.rs
├── allocations.rs
├── settlements.rs
├── debit_notes.rs
├── ageing.rs
└── reconciliation.rs

src/ageing/
├── mod.rs
├── buckets.rs
├── due_dates.rs
├── calculation.rs
├── configuration.rs
└── aggregation.rs
```

Ageing buckets must be configurable. Financial settlement accounting must remain distinct from actual payment execution.

### 5.15 Cash accounting and reconciliation

Expand `cashbook.rs` and `bank_reconciliation.rs`.

```text
src/cashbook/
├── mod.rs
├── receipts.rs
├── payments.rs
├── transfers.rs
├── petty_cash.rs
├── cash_equivalents.rs
├── balances.rs
└── reconciliation.rs

src/reconciliation/
├── mod.rs
├── session.rs
├── matching.rs
├── tolerances.rs
├── exceptions.rs
├── evidence.rs
├── approval.rs
├── completion.rs
├── bank/
│   ├── mod.rs
│   ├── statement_items.rs
│   ├── ledger_items.rs
│   ├── outstanding_items.rs
│   ├── deposits_in_transit.rs
│   └── adjustments.rs
├── subledger/
│   ├── mod.rs
│   ├── receivables.rs
│   ├── payables.rs
│   ├── inventory.rs
│   ├── assets.rs
│   ├── payroll.rs
│   └── tax.rs
└── intercompany/
    ├── mod.rs
    ├── matching.rs
    └── differences.rs
```

Reconciliation must never alter posted entries directly. Differences requiring correction must produce authorised accounting intents.

### 5.16 Assets and depreciation

Expand `depreciation.rs`.

```text
src/assets/
├── mod.rs
├── recognition.rs
├── capitalisation.rs
├── component_accounting.rs
├── carrying_amount.rs
├── subsequent_expenditure.rs
├── depreciation/
│   ├── mod.rs
│   ├── method.rs
│   ├── straight_line.rs
│   ├── reducing_balance.rs
│   ├── units_of_production.rs
│   ├── schedules.rs
│   ├── useful_life.rs
│   └── residual_value.rs
├── amortisation/
│   ├── mod.rs
│   ├── intangible_assets.rs
│   └── schedules.rs
├── impairment/
│   ├── mod.rs
│   ├── indicators.rs
│   ├── recoverable_amount.rs
│   ├── recognition.rs
│   └── reversal.rs
├── revaluation/
│   ├── mod.rs
│   ├── measurement.rs
│   └── accounting_treatment.rs
└── disposal/
    ├── mod.rs
    ├── derecognition.rs
    └── gain_or_loss.rs
```

Operational asset management belongs outside accounting. This module owns the financial treatment of assets.

### 5.17 Inventory accounting

Expand `stock_adjustments.rs`.

```text
src/inventory_accounting/
├── mod.rs
├── recognition.rs
├── acquisition_cost.rs
├── conversion_cost.rs
├── cost_assignment/
│   ├── mod.rs
│   ├── fifo.rs
│   ├── weighted_average.rs
│   └── specific_identification.rs
├── valuation/
│   ├── mod.rs
│   ├── net_realisable_value.rs
│   ├── write_downs.rs
│   └── reversals.rs
├── cost_of_sales.rs
├── stock_adjustments.rs
├── losses.rs
├── returns.rs
└── reconciliation.rs
```

The inventory domain remains authoritative for physical stock. Accounting determines recognised costs, carrying amounts and financial adjustments.

### 5.18 Expenses and cost accounting

Expand `expenses.rs`, `departments.rs` and relevant accounting portions of `measures.rs`.

```text
src/expenses/
├── mod.rs
├── recognition.rs
├── classification.rs
├── allocation.rs
├── reimbursement.rs
├── capital_or_revenue.rs
└── adjustments.rs

src/cost_accounting/
├── mod.rs
├── cost_objects.rs
├── cost_centres.rs
├── profit_centres.rs
├── direct_costs.rs
├── indirect_costs.rs
├── overheads/
│   ├── mod.rs
│   ├── pools.rs
│   ├── allocation_bases.rs
│   └── absorption.rs
├── methods/
│   ├── mod.rs
│   ├── job_costing.rs
│   ├── process_costing.rs
│   ├── activity_based.rs
│   └── standard_costing.rs
└── variances/
    ├── mod.rs
    ├── material.rs
    ├── labour.rs
    └── overhead.rs

src/dimensions/
├── mod.rs
├── departments.rs
├── projects.rs
├── segments.rs
├── funds.rs
├── classification.rs
├── allocation.rs
└── aggregation.rs
```

General forecasting and predictive analytics remain outside the accounting crate.

### 5.19 Foreign currency accounting

Expand `document_currency.rs`, `exchange.rs`, `fx_balances.rs`, `fx_revaluation.rs` and `fx_settlement.rs`.

```text
src/foreign_currency/
├── mod.rs
├── functional_currency.rs
├── transaction_currency.rs
├── presentation_currency.rs
├── document_currency.rs
├── rates/
│   ├── mod.rs
│   ├── selection.rs
│   ├── effective_date.rs
│   ├── provenance.rs
│   └── supersession.rs
├── recognition/
│   ├── mod.rs
│   ├── initial.rs
│   ├── monetary_items.rs
│   └── nonmonetary_items.rs
├── balances.rs
├── revaluation/
│   ├── mod.rs
│   ├── calculation.rs
│   ├── unrealised.rs
│   └── accounting_treatment.rs
├── settlement/
│   ├── mod.rs
│   ├── partial.rs
│   ├── full.rs
│   └── realised.rs
└── translation/
    ├── mod.rs
    ├── foreign_operations.rs
    ├── translation_differences.rs
    └── presentation.rs
```

Vimbai must not impose two or six decimal places universally. Currency precision, calculation precision, settlement precision and display precision must be distinguished using shared exact monetary types.

### 5.20 Tax accounting

Expand `tax.rs`, `taxes.rs` and `tax_ledger.rs`.

```text
src/tax_accounting/
├── mod.rs
├── tax_classification.rs
├── recognition.rs
├── recoverability.rs
├── tax_accounts.rs
├── indirect_tax/
│   ├── mod.rs
│   ├── input_tax.rs
│   ├── output_tax.rs
│   ├── adjustments.rs
│   └── settlement.rs
├── income_tax/
│   ├── mod.rs
│   ├── current_tax.rs
│   ├── deferred_tax.rs
│   ├── temporary_differences.rs
│   └── tax_losses.rs
├── withholding.rs
├── tax_ledger.rs
├── reconciliation.rs
└── disclosures.rs
```

Tax rates, jurisdictions and statutory rules must not be permanently hardcoded into the accounting engine.

### 5.21 Payroll accounting

Expand `payroll.rs`.

```text
src/payroll_accounting/
├── mod.rs
├── payroll_fact.rs
├── gross_remuneration.rs
├── deductions.rs
├── employer_contributions.rs
├── employee_benefits.rs
├── accrued_remuneration.rs
├── payroll_liabilities.rs
├── cost_allocation.rs
├── settlement.rs
├── adjustments.rs
└── reconciliation.rs
```

Accounting consumes authorised payroll results. It must not duplicate employee administration or payroll payment infrastructure.

### 5.22 Company and equity accounting

Expand `company_accounting.rs`.

```text
src/equity/
├── mod.rs
├── ownership_contributions.rs
├── capital_accounts.rs
├── drawings.rs
├── share_capital/
│   ├── mod.rs
│   ├── issuance.rs
│   ├── share_premium.rs
│   ├── repurchases.rs
│   └── capital_changes.rs
├── retained_earnings.rs
├── reserves.rs
├── distributions.rs
├── dividends.rs
└── changes_in_equity.rs
```

Corporate ownership registries and securities trading are outside the accounting crate.

### 5.23 Fund and public-sector accounting

Expand `fund_accounting.rs`.

```text
src/fund_accounting/
├── mod.rs
├── fund.rs
├── restricted_funds.rs
├── unrestricted_funds.rs
├── endowments.rs
├── grants/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── conditions.rs
│   ├── deferred_grants.rs
│   └── releases.rs
├── interfund_transactions.rs
├── fund_balances.rs
└── reporting.rs

src/public_sector/
├── mod.rs
├── appropriations.rs
├── commitments.rs
├── encumbrances.rs
├── non_exchange_revenue.rs
├── public_assets.rs
├── transfers.rs
├── budgetary_accounting.rs
└── reporting.rs
```

Budgetary accounting here refers to accounting for authorised appropriations and commitments, not duplicating general budgeting software.

### 5.24 Intercompany and consolidation

Expand `intercompany.rs`.

```text
src/consolidation/
├── mod.rs
├── reporting_group.rs
├── scope.rs
├── control_assessment.rs
├── ownership_interests.rs
├── account_mapping.rs
├── policy_alignment.rs
├── reporting_date_alignment.rs
├── intercompany/
│   ├── mod.rs
│   ├── transactions.rs
│   ├── balances.rs
│   ├── matching.rs
│   └── differences.rs
├── eliminations/
│   ├── mod.rs
│   ├── receivables_payables.rs
│   ├── income_expenses.rs
│   ├── unrealised_profit.rs
│   └── investments.rs
├── business_combinations/
│   ├── mod.rs
│   ├── acquisition_accounting.rs
│   ├── identifiable_net_assets.rs
│   └── goodwill.rs
├── noncontrolling_interests.rs
├── equity_method.rs
├── foreign_operations.rs
├── changes_in_control.rs
└── consolidated_statements.rs
```

Consolidation must not modify the underlying independent Books.

### 5.25 Advanced accounting treatments

```text
src/specialised/
├── mod.rs
├── leases/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── lease_liability.rs
│   ├── right_of_use_asset.rs
│   ├── modifications.rs
│   └── disclosures.rs
├── financial_instruments/
│   ├── mod.rs
│   ├── classification.rs
│   ├── recognition.rs
│   ├── measurement.rs
│   ├── impairment.rs
│   ├── derecognition.rs
│   └── disclosures.rs
├── provisions/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── measurement.rs
│   ├── contingencies.rs
│   └── settlement.rs
├── borrowing_costs/
│   ├── mod.rs
│   ├── capitalisation.rs
│   └── expense_recognition.rs
├── employee_benefits/
│   ├── mod.rs
│   ├── short_term.rs
│   ├── post_employment.rs
│   └── termination.rs
├── agriculture/
│   ├── mod.rs
│   ├── biological_assets.rs
│   └── agricultural_produce.rs
└── hyperinflation/
    ├── mod.rs
    ├── applicability.rs
    ├── price_indices.rs
    ├── restatement.rs
    └── disclosures.rs
```

These are proposed extensions for broader accounting coverage. They have not been established as existing implementations.

### 5.26 Opening balances, suspense and migration

Expand `opening_balances.rs` and `suspense.rs`.

```text
src/opening_balances/
├── mod.rs
├── preparation.rs
├── account_mapping.rs
├── validation.rs
├── supporting_evidence.rs
├── posting.rs
└── reconciliation.rs

src/suspense/
├── mod.rs
├── recognition.rs
├── classification.rs
├── unresolved_items.rs
├── investigation.rs
├── clearance.rs
└── reporting.rs

src/migration/
├── mod.rs
├── accounting_mapping.rs
├── historical_balances.rs
├── historical_transactions.rs
├── opening_position.rs
├── reconciliation.rs
├── cutover.rs
└── verification.rs
```

OCR, document parsing and external system connectors supply evidence to accounting. They must not bypass accounting validation.

### 5.27 Accounting corrections

```text
src/corrections/
├── mod.rs
├── error_classification.rs
├── current_period.rs
├── prior_period.rs
├── reversal_intent.rs
├── replacement_intent.rs
├── adjustment_intent.rs
├── restatement.rs
├── materiality.rs
├── disclosure.rs
└── verification.rs
```

Accounting determines the required corrective treatment. Ledger-core validates the reversal or replacement against immutable historical entries.

### 5.28 Accounting search, progress and measures

Expand `find.rs`, `progress.rs` and `measures.rs`.

```text
src/queries/
├── mod.rs
├── account_search.rs
├── transaction_search.rs
├── accounting_filters.rs
├── historical_activity.rs
├── pagination.rs
└── drill_down.rs

src/progress/
├── mod.rs
├── accounting_completion.rs
├── pending_items.rs
├── reconciliation_status.rs
├── compliance_status.rs
└── reporting_readiness.rs

src/measures/
├── mod.rs
├── carrying_amounts.rs
├── recognised_amounts.rs
├── accounting_aggregates.rs
├── gross_profit.rs
├── net_profit.rs
└── working_capital_components.rs
```

Only accounting-derived measures belong here. General-purpose statistical and predictive analysis belongs in analytics.

### 6\. Continuous accounting consistency model

A financial report must identify the authoritative ledger revision from which it was generated.

If a projection has not caught up, Vimbai must either calculate from the authoritative snapshot, wait within an authorised resource budget or explicitly return the earlier revision with its freshness status.

It must not combine inconsistent revisions and present them as one accurate financial statement.

### 7\. Universal accounting scalability

Vimbai must scale from one offline personal Book to multinational organisations operating billions of financial records.

| Deployment                 | Accounting behaviour                           |
| -------------------------- | ---------------------------------------------- |
| Personal offline device    | Local accounting and immediate reports         |
| Household                  | Shared accounting with appropriate permissions |
| Sole trader                | Cash or accrual accounting                     |
| Small business             | Receivables, payables, assets and taxation     |
| Enterprise                 | Multiple departments, entities and currencies  |
| Financial institution      | Specialised financial instrument accounting    |
| Government                 | Public-sector and fund accounting              |
| International organisation | Multi-framework reporting and consolidation    |

All use the same accounting engine with different policies, capabilities and reporting requirements.

### Scalability requirements

* No arbitrary transaction-count limits.

* No silent truncation of accounting results.

* Resource-aware streaming and pagination.

* Incremental accounting projections.

* Historical checkpoints.

* Deterministic parallel calculation.

* Bounded memory consumption.

* Configurable workload budgets.

* Tenant and Book failure isolation.

* Cancellation and resumable processing.

* Rebuildable derived accounting state.

* Support for both embedded and distributed deployment.

Physical resource constraints remain necessary. They must be explicit, configurable and safely enforced rather than hidden inside accounting calculations.

### 8\. Security and governance

```text
src/governance/
├── mod.rs
├── accounting_permissions.rs
├── approval_requirements.rs
├── segregation_of_duties.rs
├── materiality_controls.rs
├── policy_changes.rs
├── restricted_periods.rs
├── exceptional_transactions.rs
├── evidence_requirements.rs
└── audit_requirements.rs
```

Accounting defines the business controls required for particular accounting actions. The security infrastructure enforces identity, RBAC, ABAC and authorisation.

All posting producers, including automated depreciation, tax adjustments and revenue recognition, must follow the same security and integrity requirements as manually entered transactions.

### 9\. Accounting reliability and recovery

```text
src/reliability/
├── mod.rs
├── operation_identity.rs
├── retry_classification.rs
├── incomplete_work.rs
├── recovery_coordinator.rs
├── projection_rebuild.rs
├── reconciliation_after_recovery.rs
├── consistency_checks.rs
└── diagnostics.rs
```

Accounting must survive application termination, power loss, interrupted synchronisation, database failures and repeated transaction submissions.

Physical backup, database recovery and cryptographic integrity verification remain delegated to their authoritative infrastructure components.

### 10\. Extensibility

```text
src/extensions/
├── mod.rs
├── registry.rs
├── accounting_rule.rs
├── accounting_treatment.rs
├── framework_provider.rs
├── report_definition.rs
├── capability_negotiation.rs
├── compatibility.rs
└── validation.rs
```

Adding a new Book type, industry, jurisdiction, accounting framework or financial report must not require rewriting the entire accounting crate.

Extensions must not override mandatory ledger integrity or security controls.

### 11\. Accounting assets and machine-readable contracts

```text
assets/
├── accounting-standards.json
├── schemas/
│   ├── accounting-standard.schema.json
│   ├── accounting-policy.schema.json
│   ├── chart-template.schema.json
│   └── report-definition.schema.json
├── standards/
│   ├── registry.json
│   ├── ifrs/
│   ├── ifrs-for-smes/
│   ├── ipsas/
│   ├── national/
│   └── special-purpose/
├── chart-templates/
│   ├── personal/
│   ├── household/
│   ├── commercial/
│   ├── nonprofit/
│   └── public-sector/
└── report-definitions/
    ├── financial-position/
    ├── profit-or-loss/
    ├── cash-flow/
    ├── changes-in-equity/
    └── disclosures/

contracts/
├── accounting-command.schema.json
├── accounting-event.schema.json
├── accounting-decision.schema.json
├── posting-intent.schema.json
├── report-request.schema.json
├── report-snapshot.schema.json
├── compliance-result.schema.json
└── compatibility-policy.json
```

Standard definitions must respect applicable licensing restrictions. Machine-readable requirements must have authoritative provenance and must not imply that unverified rules constitute complete implementation of a published standard.

### 12\. Testing and verification architecture

```text
tests/
├── principles/
├── standards/
├── policies/
├── chart/
├── bookkeeping/
├── continuous/
├── temporal/
├── reporting/
├── periods/
├── accruals/
├── revenue_recognition/
├── receivables/
├── payables/
├── reconciliation/
├── assets/
├── inventory/
├── cost_accounting/
├── foreign_currency/
├── taxation/
├── payroll/
├── equity/
├── fund_accounting/
├── public_sector/
├── consolidation/
├── specialised/
├── migration/
├── corrections/
├── integration/
│   ├── ledger_contract.rs
│   ├── sqlite_conformance.rs
│   ├── postgres_conformance.rs
│   ├── security_enforcement.rs
│   └── continuous_reporting.rs
├── properties/
│   ├── accounting_equation.rs
│   ├── deterministic_recognition.rs
│   ├── allocation_conservation.rs
│   ├── currency_conservation.rs
│   └── report_consistency.rs
├── concurrency/
│   ├── concurrent_posting.rs
│   ├── report_during_posting.rs
│   ├── duplicate_submission.rs
│   └── concurrent_policy_change.rs
├── recovery/
│   ├── interrupted_processing.rs
│   ├── projection_rebuild.rs
│   └── replay_equivalence.rs
└── regression/
    ├── large_ledger_reporting.rs
    ├── historical_account_usage.rs
    ├── atomic_revenue_recognition.rs
    └── compliance_without_evidence.rs

benches/
├── transaction_processing.rs
├── report_generation.rs
├── incremental_projections.rs
├── consolidation.rs
├── account_hierarchy.rs
└── large_scale_reconciliation.rs

examples/
├── personal_accounting.rs
├── household_accounting.rs
├── sole_trader.rs
├── accrual_accounting.rs
├── multi_currency.rs
├── continuous_reporting.rs
├── fund_accounting.rs
└── consolidated_reporting.rs
```

### 13\. Existing file migration matrix

Every existing source file must be accounted for during restructuring.

| Existing file          | Target ownership                                       |
| ---------------------- | ------------------------------------------------------ |
| accruals.rs            | accruals/                                              |
| aged_payables.rs       | payables/                                              |
| aged_receivables.rs    | receivables/                                           |
| ageing.rs              | ageing/                                                |
| bad_debts.rs           | receivables/impairment/                                |
| balance_sheet.rs       | reporting/statements/financial_position/               |
| bank_reconciliation.rs | reconciliation/bank/                                   |
| bookkeeping.rs         | bookkeeping/                                           |
| cash_flow.rs           | reporting/statements/cash_flow/                        |
| cash_flow_schedule.rs  | Cash flow schedules                                    |
| cashbook.rs            | cashbook/                                              |
| chart.rs               | chart/                                                 |
| company_accounting.rs  | equity/ and applicable accounting modules              |
| departments.rs         | dimensions/ and cost accounting                        |
| depreciation.rs        | assets/depreciation/                                   |
| document_currency.rs   | foreign_currency/                                      |
| doubtful_debts.rs      | receivables/impairment/                                |
| exchange.rs            | foreign_currency/rates/                                |
| expenses.rs            | expenses/                                              |
| facts.rs               | facts/                                                 |
| find.rs                | queries/                                               |
| fund_accounting.rs     | fund_accounting/                                       |
| fx_balances.rs         | foreign_currency/                                      |
| fx_revaluation.rs      | foreign_currency/revaluation/                          |
| fx_settlement.rs       | foreign_currency/settlement/                           |
| ifrs_reports.rs        | reporting/ and standards applicability                 |
| intercompany.rs        | consolidation/intercompany/                            |
| ledger_book.rs         | ledger_book/                                           |
| lib.rs                 | Public crate interface                                 |
| measures.rs            | measures/ and appropriate external analytics ownership |
| opening_balances.rs    | opening_balances/                                      |
| payroll.rs             | payroll_accounting/                                    |
| periods.rs             | periods/                                               |
| progress.rs            | progress/                                              |
| revenue_recognition.rs | revenue_recognition/                                   |
| standards.rs           | standards/                                             |
| stock_adjustments.rs   | inventory_accounting/                                  |
| subsidiary_journals.rs | subsidiary_journals/                                   |
| suspense.rs            | suspense/                                              |
| tax.rs                 | tax_accounting/                                        |
| tax_ledger.rs          | tax_accounting/                                        |
| taxes.rs               | tax_accounting/                                        |
| trading_account.rs     | reporting/statements/trading_account/                  |
| year_end_close.rs      | periods/year_end/                                      |

This migration matrix is provisional at the function level. Individual functions must be inspected before relocation.

### 14\. Production acceptance requirements

| Guarantee            | Required evidence                                             |
| -------------------- | ------------------------------------------------------------- |
| Correctness          | Verified accounting calculations and applicable standards     |
| Atomicity            | No partially committed accounting operations                  |
| Consistency          | Financial statements reconcile to authoritative records       |
| Idempotency          | Repeated submissions cannot duplicate financial effects       |
| Determinism          | Equivalent inputs and policies produce equivalent decisions   |
| Immutability         | No destructive modification of posted financial records       |
| Concurrency          | Concurrent accounting operations preserve correctness         |
| Scalability          | No silently truncated reports or fixed record ceilings        |
| Recoverability       | Interrupted accounting processing can safely resume           |
| Security             | Every financial action is appropriately authorised            |
| Traceability         | Every recognised amount has supporting provenance             |
| Temporal correctness | Historical and current reports are reproducible               |
| Interoperability     | Shared contracts remain compatible                            |
| Extensibility        | New accounting capabilities do not require engine rewrites    |
| Offline operation    | Core accounting does not require internet connectivity        |
| Failure isolation    | Failure in one Book does not corrupt other Books              |
| Resource safety      | Large workloads cannot cause uncontrolled resource exhaustion |

### 15\. Documentation standards

Every directory, nested directory and implementation file should have a corresponding design contract following the repository's established documentation conventions.

Each contract must define its purpose, scope, ownership, exclusions, dependencies, public interfaces, inputs, outputs, accounting invariants, security requirements, concurrency behaviour, failure modes, resource requirements, recovery behaviour, compatibility, testing requirements, acceptance criteria and freeze criteria.

No file should be considered implementation-ready merely because its filename and purpose have been specified.

### 16\. Implementation sequence

| Phase | Work                                                                  |
| ----- | --------------------------------------------------------------------- |
| 1     | Complete source and dependency inspection                             |
| 2     | Resolve existing correctness and atomicity defects                    |
| 3     | Establish authoritative accounting contracts                          |
| 4     | Extract principles, standards and policies                            |
| 5     | Restructure chart, facts and bookkeeping                              |
| 6     | Reconcile ledger-core integration                                     |
| 7     | Implement continuous and temporal accounting                          |
| 8     | Establish consistent financial reporting                              |
| 9     | Expand existing specialised accounting functionality                  |
| 10    | Implement universal framework extensions                              |
| 11    | Verify security, concurrency and recovery                             |
| 12    | Complete performance and cross-backend conformance                    |
| 13    | Complete per-file design documentation                                |
| 14    | Establish D4 design readiness and subsequent implementation readiness |

### 17\. Repository verification status and limitations

Access actual Vimbai repository

Completed

Pin repository commit

Completed

Inspect accounting directory tree

Completed

Account for every existing source filename

Completed

Recover available ACCOUNT discussion requirements

Completed

Inspect every source file in full

Pending

Verify all neighbouring crate contracts

Pending

Verify repository documentation conventions

Pending

Complete individual file design contracts

Pending

Certify D4 readiness

Pending

This is a repository-tree-aligned architectural draft, not yet a fully verified, implementation-ready design document.

I verified the actual accounting directory and its existing files, but I have not completed line-by-line source inspection or verified every neighbouring crate. The complete original ACCOUNT transcript was also not available; its recoverable requirements were incorporated.

The proposed new directories and files are architectural decisions, not claims about existing repository functionality. No repository files were modified.

The central design requirement remains that Vimbai should perform accounting continuously, correctly, securely and independently of reporting-period closure, while retaining ledger-core as the authoritative financial integrity kernel.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 097 reconciliation.** Qualified posting must verify balance and authority independently of group divestiture suggestions, IFRS-labelled models or consolidation output. See [xtask companion coverage](../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).

**Batch 093 implementation handoff reconciliation.** New Company Book does not recognize legacy debt, assets or opening balances without separate qualified owner effects. See [operation contracts](../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 092 implementation handoff reconciliation.** Credit sale recognition does not imply cash, and repayments do not re-recognize revenue. See [operation contracts](../../../../review/BATCH-092-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-092-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 091 implementation handoff reconciliation.** Use independent approved payer branch and prevent duplicate cash credits. See [operation contracts](../../../../review/BATCH-091-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-091-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 090 implementation handoff reconciliation.** Keep revenue credit, cost recovery and external refund application independently qualified and independently posted. See [operation contracts](../../../../review/BATCH-090-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-090-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 089 implementation handoff reconciliation.** Revenue and COGS need independent approved classification and durable proof, with no repeated fulfilment. See [operation contracts](../../../../review/BATCH-089-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-089-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Separate tender evidence, accounting mapping and independent posting command from accepted drafts. See [operation contracts](../../../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 083 implementation handoff reconciliation.** Accounting treatment and durable ledger proof do not follow from maintenance completion or rollup. See [operation contracts](../../../../review/BATCH-083-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-083-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 082 implementation handoff reconciliation.** No Household general-ledger or personal account effect in the initial management-only profile. See [operation contracts](../../../../review/BATCH-082-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-082-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 081 implementation handoff reconciliation.** Bind prepaid schedule to an independently qualified funding journal; do not credit cash again. See [operation contracts](../../../../review/BATCH-081-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-081-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 080 implementation handoff reconciliation.** Bind cutoff and estimate precision to approved service coverage, period and same-cut evidence; preserve original estimate and existing prepayment paths. See [operation contracts](../../../../review/BATCH-080-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-080-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 079 implementation handoff reconciliation.** Expense eligibility and durable payable evidence remain independent of settlement. See [operation contracts](../../../../review/BATCH-079-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-079-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 078 implementation handoff reconciliation.** Cash movements contribute only on qualified committed evidence; planned amounts never post. See [operation contracts](../../../../review/BATCH-078-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-078-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Physical acceptance, commercially eligible amounts, recognized income/receivables and posting remain independently qualified. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 074 implementation handoff reconciliation.** Keep contractual principal and interest schedule separate from carrying basis; avoid duplicate interest where already accrued. See [operation contracts](../../../../review/BATCH-074-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-074-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 073 implementation handoff reconciliation.** Qualified billed amount, approved allowance, partial write-off and separate recovery plan require their own periods, basis and Ledger receipts. See [operation contracts](../../../../review/BATCH-073-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-073-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 072 implementation handoff reconciliation.** Statement import is observational; adjustment and posting are separate governed effects in an eligible period. See [operation contracts](../../../../review/BATCH-072-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-072-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** For separately qualified agency treatment, distinguish gross customer amount, qualified owner obligation and earned commission; no inferred gross merchant revenue. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 070 implementation handoff reconciliation.** Classify supported principal, carrying basis, clearing and explicit fee under eligible fiscal scope; no revenue or automatic posting. See [operation contracts](../../../../review/BATCH-070-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-070-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 069 implementation handoff reconciliation.** Use qualified WIP carrying basis and independently authorized balanced reclassification; no costing calculation writes a journal. See [operation contracts](../../../../review/BATCH-069-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-069-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Scheduled draft, explicit invoice issue, earned revenue and local journal are independently qualified; no closed period bypass. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 067 implementation handoff reconciliation.** Advance receipt, liability release, revenue recognition and completion of a refund each have their own exact journal evidence and fiscal cut. See [operation contracts](../../../../review/BATCH-067-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-067-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Independently qualify A and B recognition, settlement and fiscal cuts. Group-only elimination must not reopen period or mirror local journals. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** No automatic receivable, contribution recognition or reclassification from pledge labels, bank match or restriction expiry. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 064 implementation handoff reconciliation.** An eligible five-dollar adjustment can split between COGS and carrying value; recognized liability/clearing, fiscal cut and posting remain separate. See [operation contracts](../../../../review/BATCH-064-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-064-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 063 implementation handoff reconciliation.** Do not auto-create missing equity or suspense; reconcile opening sources, exact functional balances and eligible balance-sheet chart accounts. See [operation contracts](../../../../review/BATCH-063-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-063-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Reviewed lines do not establish Accounting classification, Ledger posting, tax treatment or reimbursement; fiscal cut remains authoritative. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Add exact close-cut readiness, period epoch and late-fact targets without replacing calendar validation or historical reopen fields. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 059 implementation handoff reconciliation.** Use one qualified basis cut and evidence for each adjusted component; consideration, disposal expense and bank proceeds are separate. See [operation contracts](../../../../review/BATCH-059-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-059-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Qualify original and delta proposal separately; typed deductions and net payable retain separate balances without changing closed periods. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** FX settlement compares the qualified applied share with corresponding historical carrying basis; unapplied residual is excluded and zero-delta has no exchange line. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Budget actual and budget close do not determine journal recognition or fiscal close; export basis and authoritative journal links separately. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 055 implementation handoff reconciliation.** A later dispute principal and separately itemized fee do not rewrite the original sale, tender, period or initial merchant fee. Treat accounting interpretation and original posting independently. See [operation contracts](../../../../review/BATCH-055-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-055-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 054 implementation handoff reconciliation.** Maintain distinct gross sale, drawer, gross mobile, itemized provider fee and net bank credit. No automatic fee classification from a numerical residual. See [operation contracts](../../../../review/BATCH-054-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-054-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 053 implementation handoff reconciliation.** Distinguish vendor advance from time-based prepaid expense or receipt accrual. Later linking to an admitted bill cannot duplicate recognition or cash posting; use independent Accounting interpretation. See [operation contracts](../../../../review/BATCH-053-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-053-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 052 implementation handoff reconciliation.** Order, hold, issue, document and payment evidence are independent. No automatic recognition, reversal or period action from a partial fulfillment or cancellation. See [operation contracts](../../../../review/BATCH-052-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-052-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 051 implementation handoff reconciliation.** Relocation and quarantine do not by themselves recognize turnover, COGS or write-off. Any justified valuation or reclassification requires separate approved policy and owner evidence. See [operation contracts](../../../../review/BATCH-051-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-051-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 050 implementation handoff reconciliation.** Preserve pinned monetary stock-adjustment profile including stated amount and calendar date. The new physical count and qualified inventory value paths are separate, not retroactive substitutes. See [operation contracts](../../../../review/BATCH-050-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-050-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 049 implementation handoff reconciliation.** Received-not-invoiced, approved bill, disputed item, AP balance, allowed disbursement and Ledger posting are separately determined. Match evidence is not an accounting recognition rule. See [operation contracts](../../../../review/BATCH-049-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-049-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 048 implementation handoff reconciliation.** Recognize credit notes, external cash and cost dispositions separately. Never recognize both credit and its subsequent refund as two decreases in sales. See [operation contracts](../../../../review/BATCH-048-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-048-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 047 implementation handoff reconciliation.** Import exact historical periods, effective and recorded facts, allocation lineage and references. Older records retain source meaning; no postings or fiscal synchronization from import itself. See [operation contracts](../../../../review/BATCH-047-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-047-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 046 implementation handoff reconciliation.** Keep the existing exact one-to-one posted Cashbook reconciliation profile separately from proposed split matching. Operating month review is neither a journal nor a fiscal-period lock, reopen or filing. See [operation contracts](../../../../review/BATCH-046-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-046-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 045 implementation handoff reconciliation.** Hustle day close is not fiscal-period close. A drawer difference, count correction, expense submission or cash observation does not create financial recognition until separately admitted exact source facts and owning Ledger evidence support it. See [operation contracts](../../../../review/BATCH-045-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-045-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 043 compatibility and cutover reconciliation.** Preserve original effective/recorded dates, source scopes, exact account identities, approved policy versions and recognition receipts. Migration imports qualified history; it must not post it again. Financial recognition keeps its distinct owner stages. [Implementation gates](../../../../review/BATCH-043-IMPLEMENTATION-GATES.md) · [Synthetic verification contracts](../../../../review/BATCH-043-ACCEPTANCE-INDEX.md). The existing text remains intact. No runtime check was run.

**Batch 101 reconciliation.** New protected flows explicitly bind Book, exact amount, period fence, migration mode and authoritative effect receipt. See [depth review](../../../../review/BATCH-101-READINESS-DEPTH.md).

**Batch 103 reconciliation.** Use independently qualified numerical evidence with original rates and cuts; never infer accounting policy, completeness, or posting from numerical agreement. See [depth review](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md).

**Batch 104 reconciliation.** Use one generation and ledger cut at the protected close fence, with an immutable approval bound to one report revision. See [depth review](../../../../review/BATCH-104-REPORT-PUBLICATION-PERIOD-CLOSE.md).

**Batch 105 reconciliation.** Compare exact historical postings, period decisions, pending balances and independent match lineage without compacting or replaying owner effects. See [depth review](../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md).

**Batch 107 reconciliation.** Typed Flutter read models reflect independently scoped evidence; explicit zero, missing and unavailable stay distinct, and post intent is not a ledger receipt. See [depth review](../../../../review/BATCH-107-MOBILE-IMPLEMENTATION-PACKET.md).

**Batch 114 reconciliation.** Do not double-charge accrual and bill; use current period and operation fence and retain independent cash and application evidence. See [depth review](../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md).

**Batch 115 reconciliation.** Post stated payroll or reimbursement only at the authorized period boundary; preserve original and independent correction/settlement history. See [depth review](../../../../review/BATCH-115-PAYROLL-REIMBURSEMENT-PACKET.md).


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns fund accounting and general-ledger interpretation.

# Does not own

This file does not own reusable budget arithmetic, ledger posting, clearance, report rendering or external transfers.

# Invariants

Observed pinned source `rust/crates/domains/accounting/src/periods.rs:135` (`pub fn list_periods<G: Graph + ?Sized>(graph: &G, scope: &BookScope) -> Result<Value, StoreError> {`): The Accounting periods module exposes period listing separately from operation functions for closure and reopening.

**Revision 103: independently verified subledgers and financial statement inputs.** Accounting owns recognition, classification, measurement treatment and group adjustments. Source domains supply approved scoped facts. Inventory and Costing retain movements and layer assignment, Payroll owns pay-run facts, Taxation owns configured rules/authority observations, Ownership owns legal registry facts, and Reporting owns composition/publication. Ledger Services coordinates original operation recovery, Ledger Core validates the effect, and the adapter alone establishes durable commit.

**Recovery and cutover:** keep immutable source editions, application lifecycle, effective and recorded cuts and exact currency. A supplier note, received amount, claim, issued document, running aggregate or report render cannot establish a second authority fact. On uncertain commit resolve the original operation and its exact effect mapping, then repair dependent metadata when supported. Compare independently verified identities as well as Money before group consolidation or opening a new reporting edition; no balancing plugs or silently assumed zero. Keep legacy root public modules available and use one module root per path when implementing the proposed directory layout.

**Build order:** receivables and contract balances → independent inspection of inventory/Payroll/Taxation/fund/equity facts → original-operation posting and correction → group-only adjustments → published reporting snapshots with exact explicit coverage. Stage and compare scoped old outputs without changing prior editions. Feature acceptance fixtures below are designs, not tests of implemented source.

**Revision 102: fact-to-treatment-to-durable-effect readiness.** Apply universally across authorized consumers, across all supported Books, using registered policy rather than hardcoded caller or profile selection. Exact business facts and scope come from owner ports; Accounting owns interpretation, recognition and treatment; Common/Calculations supply reusable arithmetic; Ledger Services coordinates submission/readback; Core validates canonical effects and adapters prove atomic persistence. No policy label, uploaded document, provider acknowledgement, matching amount or generated report replaces the next owner's evidence.

**Preserve existing surface:** the `facts.rs`, `ledger_book.rs`, `opening_balances.rs`, `cashbook.rs` and `periods.rs` roots already contain public behavior. Proposed siblings `src/<module>/mod.rs` and file modules are layout work, not compiled code. During implementation designate one Rust module root, keeping old exports through a compatibility facade or qualified explicit routing; never declare two competing roots or drop legacy shapes from reorganization. Preserve safe source-specific branches during migration, and make the stronger evidence path explicit.

**Build order:** scoped fact vocabulary and owner ports → approved policy/period resolution → exact recognition and posting intent → durable receipt recovery and separate correction effects → opening-position cutover → cashbook and qualified queries. Stage exact account and supplier mapping and compare independent source and resulting owner effects before switching. If the original write outcome is unknown, resolve it using the original operation before creating, repairing or reapplying downstream metadata. Keep historical reports distinguishable from restatements.

Revision 53 source observation at 2187ba166dcc (blob 537091d98d3de14aed769e547e80fb41e667c7ae): Accounting includes company equity, fund, intercompany and IFRS reporting modules.

Proposed protected behavior: Constituent Books remain independent; group reporting overlay does not mutate their holdings or ledgers.

Revision 46 source observation at 2187ba166dcc (blob 537091d98d3de14aed769e547e80fb41e667c7ae): Accounting contains statement, FX and period modules.

Proposed protected behavior: Accounting chooses financial interpretation; Ledger Core validates and authoritative store commits. No cash movement inferred.

Revision 37 source observation at 2187ba166dcc (blob 537091d98d3de14aed769e547e80fb41e667c7ae): Current fund accounting module computes fund net assets from balance, income and expenses; financial interpretation remains Accounting.
Proposed protected behavior: Map qualified statutory control events to Accounting evidence without treating restriction, approval, or reservation as financial recognition. Refund and reversal use separate authorized accounting effects.

Reconciliation rule: Preserve period identity and observed closure edition independently from report generation; reporting period selection cannot itself change period state.

# Integration

```text
signed institutional instrument and approved evidence
   ↓
public finance authority and accountable owner handoffs
   ↓
qualified Budgeting, Treasury, Accounting and Reporting consumers
```

# Scalability

No semantic limit is imposed on institution, fund, instrument or exact amount cardinality. Enforce authorization and per-scope resource budgets.

# Determinism

Freeze legal revision, cut, currency and tie-breaking order; replay only with the original scope and identity.

# Resource safety

Use Safe Rust and bounded native concurrency. No external waits under write locks.

# Errors

Distinguish incomplete, refused, stale version, insufficient authority, unsupported atomicity and unknown commit.

# Serialization

Separate holder/control scope, precise decimal amount with currency, ownership revision, source cut and typed owner receipt.

Keep exact decimal text, currency, input digest, cut and durable effect proof distinct; compatibility values cannot qualify as exact.

Keep stable relationships among fund, classification, journal, counterparty evidence and authoritative period.

# Testing

File-specific proposed acceptance (NotRun): Mock list period P with no verified closure evidence and a rendered report of P; retain open or unqualified closure and no inferred accounting lock.

**Revision 103 proposed acceptance register.** New scenarios below are NotRun.

- **ACC103-01 (NotRun).** Given: A USD 100 issued invoice receives USD 30 externally verified, but allocation is pending. Expected: Keep USD 100 due until committed allocation; afterwards return exactly USD 70 with original invoice and receipt retained.

- **ACC103-02 (NotRun).** Given: A USD 100 receivable has a USD 15 approved allowance but no write-off authority. Expected: Preserve gross USD 100 and allowance USD 15 separately, and show applicable net as qualified only after owner proof. No clearance or payment is inferred.

- **ACC103-03 (NotRun).** Given: USD 1,200 obligation has USD 500 recognized, later completes with USD 700 earned. Posting succeeds and updating the contract is interrupted. Expected: Exactly USD 700 new effect; re-read original operation and repair metadata without another journal. Draft total or obligation price alone is not recognized.

- **ACC103-04 (NotRun).** Given: Three units received, two accepted and one quarantined, each USD 10. A sales view requests profit before accepted issue cost evidence is available. Expected: Recognize only eligible evidenced amounts/cut; known two accepted units USD 20 cannot be substituted for exact issued cost. Show missing cost explicitly.

- **ACC103-05 (NotRun).** Given: An approved payroll original shows 24 hours at USD 10, then 26 hours are approved after period closure. Expected: Preserve original USD 240, prepare separate governed USD 20 adjustment, and do not claim settlement or rewrite original.

- **ACC103-06 (NotRun).** Given: Tax calculation returns USD 30, filing authority has not accepted a submission, and a USD 30 provider observation exists. Expected: Report calculation, filing, settlement verification and ledger application separately. Neither early event can be promoted.

- **ACC103-07 (NotRun).** Given: A grant of USD 500 has USD 300 received and USD 100 conditions fulfilled under approved policy; delivery acknowledgement is the only evidence left for the other conditions. Expected: Show pledge, receipt and justified release separately. The outstanding restriction is retained; no grant recognized purely from acknowledgement.

- **ACC103-08 (NotRun).** Given: A USD 100 dividend is declared and local history shows a posted liability, but there is no verified payment receipt. Expected: Retain declaration and qualified payable effect; payment remains unknown and must not modify legal share records.

- **ACC103-09 (NotRun).** Given: Two member Books carry equal numbers in different currencies; the group view has valid authorization on only one side. Expected: Keep incomparable or limited match, do not reveal restricted entity IDs, and do not adjust either member's independent ledger.

- **ACC103-10 (NotRun).** Given: Qualified scope shows USD 85 revenue and USD 10 expenses; stock issue cost is unavailable and a render was generated. Expected: Show verified components, but not USD 75 qualified profit; publication and delivery remain separately unproved.

**Revision 102 proposed acceptance register.** New scenarios below are NotRun.

- **ACC102-01 (NotRun).** Given: Two domains send the same reference and numeric amount for two different scoped owner facts. Expected: Keep independent identities, policies and effect references. Match only actual scoped original IDs and equivalent content.

- **ACC102-02 (NotRun).** Given: An invoice shows USD 100 outstanding and a verified USD 30 incoming cash observation arrives before authorized allocation. Expected: Retain separate observations; outstanding stays USD 100 until the verified allocation. After authorized application it is USD 70. Never book sale revenue a second time.

- **ACC102-03 (NotRun).** Given: Nine of twelve ordered units were independently accepted; the supplier invoice states twelve and a payment provider reports received. Expected: Only accepted/supported facts qualify for the governed accounting decision; unresolved quantity stays explicit and provider status does not prove allocation or posting.

- **ACC102-04 (NotRun).** Given: Ledger append commits but Accounting metadata persistence fails after response loss. Expected: Resolve original operation and verify exact durable receipt; repair metadata without a second journal or inferred rollback.

- **ACC102-05 (NotRun).** Given: Opening debits and credits both total USD 500. A supplier balance was mapped to the wrong stable account ID. Expected: Block cutover despite exact totals. Preserve staged prior states and require verified source mapping and independent readback.

- **ACC102-06 (NotRun).** Given: Two active policies give different treatment to the same fact at the effective date, with no declared precedence. Expected: Return ambiguity and send no protected intent. Historic edition remains readable and no reporting basis is silently substituted.

- **ACC102-07 (NotRun).** Given: Two bank rows share reference, date and USD 20 amount and neither has a unique attachment. Expected: Return ambiguous, preserve exact residual and open discrepancy, and neither apply nor claim settlement.

- **ACC102-08 (NotRun).** Given: An adjustment is recorded March 5 for February 28 economic effect. Expected: February as-known before March remains unchanged; a qualifying later effective view includes the correction with lineage.

- **ACC102-09 (NotRun).** Given: One actor without independent approval tries to bypass a required second decision by changing the record label. Expected: Refuse the protected action; label or arithmetic success does not grant authority.

- **ACC102-10 (NotRun).** Given: Original USD 120 receivable remains immutable. A USD 40 qualifying correction is recorded once; an earlier attempted adjustment has no receipt. Expected: Show USD 80 under later qualified cut without losing original USD 120 or counting pending adjustment.

- **ACC102-11 (NotRun).** Given: An owner endpoint accepts the Accounting request but cannot yet supply scoped durable outcome evidence. Expected: Report pending/unknown; do not treat transport success as completed posting, and resolve with the original operation.

- **ACC102-12 (NotRun).** Given: An open-period validation is completed before a concurrent close commits a newer period state. Expected: Protected write checks current version, declines stale request, and preserves original effective date; any adjustment needs explicit decision.

- **ACC102-13 (NotRun).** Given: Revenue is USD 85 and confirmed other expenses USD 10, but cost of goods sold is unknown. Expected: Do not show USD 75 as verified profit. Retain verified component amounts, missing cost and incomplete reporting grade.

Proposed acceptance IDs GCX05, GCX06, GCX11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs ML04, ML06, ML09, ML12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs PF05, PF07, PF11, PF12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

## Revision 104: Accruals, assets, FX and accounting close

Preserve all prior runtime APIs and notes. This batch maps 193 previously uncovered module companions to the pinned implementation plan, including Cost Accounting, Dimensions, Chart, Continuous Accounting and Reliability. Migrate in order: pin chart and dimension revisions; qualify measurement inputs; separate intent from verified posting; reconcile projections and cutoff coverage; then enable governed close. Where a flat file currently implements a module, move the existing entry points to the new layout only after parity, preserving paths through compatibility exports and compiling only one root. Use the [Rev104 acceptance fixtures](ACCOUNTING-CUTOVER-ACCEPTANCE-104.md) before declaring cutover readiness. A posting with no close/receipt record is unresolved until it can be matched by original identity; do not repost it or mark completion from amount equality.


## Revision 105: Evidence-qualified accounting, reporting and migration

167 new companions finish the listed planned paths in the thirteen selected families. Keep both source and candidate ledgers intact while verifying stable IDs, currency totals, scoped date policies and original receipts. Move flat modules into the expanded structure only after runtime parity and retain legacy APIs without duplicate module roots. Standards and Principles are not reconciled by this batch. See [Rev105 acceptance](ACCOUNTING-EVIDENCE-ACCEPTANCE-105.md) before cutover.


## Revision 106: Evidence-qualified accounting principles and standards

This batch adds 99 co-located companions. All 740 distinct source paths enumerated by the checked `src/<family>/` directory trees now have an existing source or a co-located companion in the cumulative handoff; this does not prove implementation availability or coverage of paths not in those trees.

[Standards implementation at 2187ba1](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/src/standards.rs): configuration replacement deletes the old row before creating its successor; the compliance route defaults omitted validation rows to pass and replaces stored checks for the organization within the queried rows. Those legacy outcomes are not qualified evidence. Preserve compatibility explicitly; the new results must not inherit these defaults.

Implementation order: add versioned rule and evidence types; qualify scope and precedence; compare the compatibility adapter and candidate views in isolation; create an immutable successor assessment and configuration, then publish only on expected revision and coverage; preserve old response fields separately from the qualified status. Before enabling the qualified path, pass the [Rev106 acceptance scenarios](ACCOUNTING-QUALIFICATION-ACCEPTANCE-106.md). Keep sources, current feature coverage and prior requirements intact.

## Rev154: Accounting file-level implementation readiness

The pinned map contains 822 Rust paths. This overlay adds 83 missing colocated contracts and preserves original source and design content. [Acceptance and compatibility](ACCOUNTING-ACCEPTANCE-154.md) documents the qualified boundary; new acceptance is NotRun. No source or workflow changed.
