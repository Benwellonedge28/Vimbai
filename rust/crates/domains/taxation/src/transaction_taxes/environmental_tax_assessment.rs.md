<!-- Taxation environmental tax assessment contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the environmental tax assessment contract for Taxation `transaction_taxes`. The planned target `src/transaction_taxes/environmental_tax_assessment.rs` appears in the pinned master at source line 1466.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only; no external dispatch, physical control, or financial effect.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. For environmental tax assessment, require qualified source, scope, method, cutoff and completeness. Evidence presence alone and an empty sample cannot qualify a passed control.

# Integration

~~~text
qualified source facts and applicable approved policy edition
   ↓
Taxation environmental tax assessment contract
   ↓
typed regime results and independent recognition
~~~

# Scalability

No semantic limit is imposed on eligible environmental tax assessment work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A fixture has an assessed line plus a possible exemption with no evidence. Keep exemption unresolved; qualification requires independently reviewed evidence and never rewrites historical determination. Separate synthetic fixture: Internal test-only record, with a supplied fictional policy and no legal determination or filing: Keep the numeric values equal but substitute the scoped environmental tax assessment evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
