<!-- Src Employment Contracts composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src employment contracts module surface and declared child composition, including `contract_acceptance.rs`, `contract_amendment.rs`, `contract_commencement.rs`, `contract_offer.rs`, `contract_reference.rs`, `contract_renewal.rs`, `contract_requirement.rs`, `employment_contract_profile.rs`, `termination_reference.rs`, `verification.rs`. The pinned owner design declares `src/employment_contracts/mod.rs` at line 685.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Expose these declared child interfaces: `collective/`, `contract_acceptance.rs`, `contract_amendment.rs`, `contract_commencement.rs`, `contract_offer.rs`, `contract_reference.rs`, `contract_renewal.rs`, `contract_requirement.rs`, `employment_contract_profile.rs`, `fixed_term/`, `permanent/`, `temporary/`, `termination_reference.rs`, `verification.rs`. Importing them does not create a workforce record, grant access or execute an effect. Keep the previously verified interfaces `contract_acceptance.rs`, `contract_amendment.rs`, `contract_commencement.rs`, `contract_offer.rs`, `contract_reference.rs`, `contract_renewal.rs`, `contract_requirement.rs`, `employment_contract_profile.rs`, `termination_reference.rs`, `verification.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
authorized contract, profile and governing terms references
   ↓
Src Employment Contracts composition boundary
   ↓
employment and qualified payroll intake
~~~

# Scalability

No semantic limit is imposed on eligible employment contracts module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnavailable`, `ContractConflict`, `JurisdictionUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A fixed-term contract extension is offered but not accepted. The previous effective end remains operative, and a pending offer cannot qualify worked time under the later period. Exercise the composition with the verified neighboring interfaces `contract_acceptance.rs`, `contract_amendment.rs`, `contract_commencement.rs`, `contract_offer.rs`, `contract_reference.rs`, `contract_renewal.rs`, `contract_requirement.rs`, `employment_contract_profile.rs`, `termination_reference.rs`, `verification.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
