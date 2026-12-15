# Proposed implementation directory architecture

Design candidate only; module names are proposed, not verified upstream APIs. Existing source paths remain until callers are migrated. No new independent financial ledger or math library.

## src/api/

`mod.rs`: expose only the group contract; no business logic.

- `commands.rs`: Versioned neutral interface for commands.
- `queries.rs`: Versioned neutral interface for queries.
- `outcomes.rs`: Versioned neutral interface for outcomes.
- `capabilities.rs`: Versioned neutral interface for capabilities.
- `errors.rs`: Versioned neutral interface for errors.

## src/engine/

`mod.rs`: expose only the group contract; no business logic.

- `recognition.rs`: Accounting-owned decision logic for recognition.
- `derecognition.rs`: Accounting-owned decision logic for derecognition.
- `classification.rs`: Accounting-owned decision logic for classification.
- `measurement_policy.rs`: Accounting-owned decision logic for measurement policy.
- `treatment.rs`: Accounting-owned decision logic for treatment.
- `posting_intent.rs`: Accounting-owned decision logic for posting intent.
- `recognition_identity.rs`: Accounting-owned decision logic for recognition identity.

## src/policy/

`mod.rs`: expose only the group contract; no business logic.

- `resolution.rs`: Accounting policy semantics for resolution.
- `versions.rs`: Accounting policy semantics for versions.
- `precedence.rs`: Accounting policy semantics for precedence.
- `transitions.rs`: Accounting policy semantics for transitions.
- `judgments.rs`: Accounting policy semantics for judgments.

## src/temporal/

`mod.rs`: expose only the group contract; no business logic.

- `as_of.rs`: Accounting temporal semantics for as of.
- `period_governance.rs`: Accounting temporal semantics for period governance.
- `continuous.rs`: Accounting temporal semantics for continuous.
- `historical_replay.rs`: Accounting temporal semantics for historical replay.

## src/statements/

`mod.rs`: expose only the group contract; no business logic.

- `definitions.rs`: Accounting statement semantics for definitions.
- `classification.rs`: Accounting statement semantics for classification.
- `disclosures.rs`: Accounting statement semantics for disclosures.
- `comparatives.rs`: Accounting statement semantics for comparatives.
- `reconciliation.rs`: Accounting statement semantics for reconciliation.

## src/perspectives/

`mod.rs`: expose only the group contract; no business logic.

- `dimensions.rs`: Shared engine configuration and accounting semantics for dimensions.
- `project.rs`: Shared engine configuration and accounting semantics for project.
- `product.rs`: Shared engine configuration and accounting semantics for product.
- `fund.rs`: Shared engine configuration and accounting semantics for fund.
- `contract.rs`: Shared engine configuration and accounting semantics for contract.
- `consolidation.rs`: Shared engine configuration and accounting semantics for consolidation.

## src/execution/

`mod.rs`: expose only the group contract; no business logic.

- `ports.rs`: Orchestration through authoritative injected ports for ports.
- `submission.rs`: Orchestration through authoritative injected ports for submission.
- `outcome_resolution.rs`: Orchestration through authoritative injected ports for outcome resolution.
- `provisional.rs`: Orchestration through authoritative injected ports for provisional.
- `recovery.rs`: Orchestration through authoritative injected ports for recovery.

## src/extensions/

`mod.rs`: expose only the group contract; no business logic.

- `registry.rs`: Validated accounting treatment extensibility for registry.
- `validation.rs`: Validated accounting treatment extensibility for validation.
- `compatibility.rs`: Validated accounting treatment extensibility for compatibility.

## src/compatibility/

`mod.rs`: expose only the group contract; no business logic.

- `legacy_api.rs`: Preservation and migration for legacy api.
- `migration.rs`: Preservation and migration for migration.
- `historical_results.rs`: Preservation and migration for historical results.

## Dependency gates
Only declared Common types and approved unique Calculations capabilities; no upstream implementation inspection. Ledger Core validates financial effects; ledger services resolves evidence and outcomes; adapter commits. No consumer crate dependency or consumer-name dispatch. Missing upstream contract blocks integration, not permission to copy.

## Acceptance
Compile existing callers, exercise unknown consumer, compare historical outputs, verify exact money and receipt binding, test offline uncertain outcomes. Proposed file splits require full body review before moving code.

## src/treatments/ — batch 107 extension

`mod.rs`: exports admitted interfaces only.

- `accruals.rs`: incremental accrual or reversal intent.
- `revenue.rs`: recognition or deferral intent.
- `receivables.rs`: carrying amount treatment and impairment intent.
- `payables.rs`: liability recognition or extinguishment intent.
- `cash.rs`: cash classification or correction intent.
- `assets.rs`: capitalisation, depreciation or disposal treatment.
- `inventory.rs`: inventory recognition, expense or write-down intent.
- `expenses.rs`: expense, prepayment or release intent.
- `foreign_currency.rs`: translation, settlement or remeasurement treatment.
- `tax.rs`: tax asset, liability or expense treatment.
- `employee_benefits.rs`: expense, liability and settlement treatment.
- `equity.rs`: equity classification and movement intent.
- `corrections.rs`: linked adjustment or opening/closing intent.
- `financial_instruments.rs`: recognition, impairment and presentation treatment.
- `leases.rs`: lease recognition and modification treatment.
- `provisions.rs`: provision recognition, revision or disclosure decision.
- `business_combinations.rs`: acquisition treatment and goodwill or bargain assessment.
- `specialised.rs`: shared engine treatment or explicit unsupported outcome.

See SPECIALISED-TREATMENT-FILE-CONTRACTS-107.md. Shared engine owns recognition identity and intent construction; perspectives provide scope, not competing treatment logic.

## Batch 108 file extensions

Existing group mod.rs files expose these contracts without business logic.

- `src/statements/financial_position.rs`: Assets, liabilities and equity lines with completeness.
- `src/statements/performance.rs`: Profit or loss and other comprehensive income lines.
- `src/statements/cash_flows.rs`: Operating, investing and financing flows and reconciliation.
- `src/statements/equity_movements.rs`: Reconciled changes in equity.
- `src/statements/budget_comparison.rs`: Accounting basis reconciliation and variance lines.
- `src/statements/notes.rs`: Versioned note semantics and cross references.
- `src/policy/applicability.rs`: Applicable requirement references or indeterminate.
- `src/policy/framework_mapping.rs`: Accounting mapping and unresolved differences.
- `src/policy/estimates.rs`: Prospective revision or error-review decision.
- `src/policy/materiality.rs`: Documented materiality judgment.
- `src/perspectives/management.rs`: Management accounting classifications and attributable results.
- `src/perspectives/segments.rs`: Segment lines and reconciliation to entity totals.
- `src/perspectives/responsibility.rs`: Responsibility accounting view.
- `src/execution/distributed_scope.rs`: Accounting completeness and provisional eligibility decision.
- `src/execution/decision_revalidation.rs`: Eligible submission or explicit stale decision.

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
