<!-- Src Employment Reconciliation module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named reconciliation module interfaces, including `annual_reconciliation.rs`, `employee_tax_record.rs`, `employer_tax_obligation.rs`, `employment_certificate_binding.rs`. The pinned owner design declares `src/employment/reconciliation/mod.rs` at line 1237.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Do not suggest avoidance, change legal classifications or infer personal eligibility from labels. Record explicitly qualified inputs and separate tax type, period, source, extension and uncertainty. Relief/credit cannot be assumed when evidence is missing. Expose mapped local interfaces: `annual_reconciliation.rs`, `employee_tax_record.rs`, `employer_tax_obligation.rs`, `employment_certificate_binding.rs`. Importing them does not activate policy or perform an external action. Expose each previously verified child interface only in its declared role: `annual_reconciliation.rs`, `employee_tax_record.rs`, `employer_tax_obligation.rs`, `employment_certificate_binding.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified source facts and applicable approved policy edition
   ↓
Src Employment Reconciliation module boundary
   ↓
typed regime results and independent recognition
~~~

# Scalability

No semantic limit is imposed on eligible employment / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EligibilityUnverified`, `PolicyUnavailable`, `TaxBasisMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `TaxType`, `JurisdictionRef`, `FactRevision`, `PolicyEdition`, `TaxBase`, `ExactTax`, `Currency`, `Qualification`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A fixture has an assessed line plus a possible exemption with no evidence. Keep exemption unresolved; qualification requires independently reviewed evidence and never rewrites historical determination. In a synthetic composition fixture, import each previously qualified child (`annual_reconciliation.rs`, `employee_tax_record.rs`, `employer_tax_obligation.rs`, `employment_certificate_binding.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
