<!-- Src Execution interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `batch_calculation.rs`, `calculation_engine.rs`, `calculation_plan.rs`, `cancellation_contract.rs`, `execution_budget.rs`, `execution_context.rs`, `execution_receipt.rs`, `execution_status.rs`, `incremental_calculation.rs`, `streaming_calculation.rs`. The pinned owner design declares `src/execution/mod.rs` at line 854.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `batch_calculation`, `calculation_engine`, `calculation_plan`, `cancellation_contract`, `execution_budget`, `execution_context`, `execution_receipt`, `execution_status`, `incremental_calculation`, `streaming_calculation`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Verify the declared composition of these previously qualified child contracts: `batch_calculation.rs`, `calculation_engine.rs`, `calculation_plan.rs`, `cancellation_contract.rs`, `execution_budget.rs`, `execution_context.rs`, `execution_receipt.rs`, `execution_status.rs`, `incremental_calculation.rs`, `streaming_calculation.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
Pure scoped calculation requests
   ↓
Src Execution interface composition
   ↓
Bounded calculation execution
~~~

# Scalability

No semantic limit is imposed on valid execution records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by approved financial equation version, domain, candidate order and original input sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Use established bounded numeric methods for financial calculations only; distinguish failure/budget/cancellation from no root.

# Errors

Use typed MultipleCandidates / ResidualUnsupported / NoQualifiedResult / BudgetExhausted outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `plan_ref`, `request_ref`, `policy_ref`, `budget`, `status`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Root ambiguity, bounds and reproducibility (NotRun). For the financial periodic cashflow series -USD100, +USD230, -USD132, both 10% and 20% are valid IRR candidates on a declared [0%,30%] financial rate domain. Return both or explicit ambiguity under approved precision, not silently the first. Re-evaluate original residual for every qualified candidate. Force an insufficient execution budget and report incomplete/exhausted, not no root. Replay version-pinned requests with the same method/policy. For this module, compare closure over `batch_calculation.rs`, `calculation_engine.rs`, `calculation_plan.rs`, `cancellation_contract.rs`, `execution_budget.rs`, `execution_context.rs`, `execution_receipt.rs`, `execution_status.rs`, `incremental_calculation.rs`, `streaming_calculation.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
