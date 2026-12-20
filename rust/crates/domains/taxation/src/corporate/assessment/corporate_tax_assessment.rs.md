<!-- Taxation corporate tax assessment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the corporate tax assessment contract for Taxation `corporate/assessment`. The planned target `src/corporate/assessment/corporate_tax_assessment.rs` appears in the pinned master at source line 1196.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Keep corporate tax assessment exact under approved basis, edition and source, and return explicit missing or undefined status; never insert a default amount or unknown rate.

# Integration

~~~text
qualified source facts and applicable approved policy edition
   ↓
Taxation corporate tax assessment contract
   ↓
typed regime results and independent recognition
~~~

# Scalability

No semantic limit is imposed on eligible corporate tax assessment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A fixture has an assessed line plus a possible exemption with no evidence. Keep exemption unresolved; qualification requires independently reviewed evidence and never rewrites historical determination. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Compare an explicit exact zero corporate tax assessment from the pinned fixture with absent evidence for the same field. Preserve zero without coercing the absent field into a comparable numeric result.
