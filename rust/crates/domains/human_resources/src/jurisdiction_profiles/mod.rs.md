<!-- Src Jurisdiction Profiles module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named jurisdiction profiles module interfaces, including `collective_bargaining_requirements.rs`, `effective_date_resolution.rs`, `employee_privacy_requirements.rs`, `employment_law_reference.rs`, `jurisdiction_reference.rs`, `minimum_employment_terms.rs`, `minimum_remuneration_reference.rs`, `minimum_rest_requirements.rs`, `notice_requirements.rs`, `occupational_safety_requirements.rs`, `probation_requirements.rs`, `social_security_reference.rs`, `statutory_leave_requirements.rs`, `termination_requirements.rs`, `working_time_requirements.rs`. The pinned owner design declares `src/jurisdiction_profiles/mod.rs` at line 2756.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Keep contractor, volunteer and employee relationships distinct according to qualified records, not inferred legal status. Adopt changes prospectively unless independently approved with explicit historical effect. Store permit and jurisdiction verification as owner references, not a decision about legal permission. Expose these declared child interfaces: `collective_bargaining_requirements.rs`, `effective_date_resolution.rs`, `employee_privacy_requirements.rs`, `employment_law_reference.rs`, `jurisdiction_reference.rs`, `minimum_employment_terms.rs`, `minimum_remuneration_reference.rs`, `minimum_rest_requirements.rs`, `notice_requirements.rs`, `occupational_safety_requirements.rs`, `probation_requirements.rs`, `social_security_reference.rs`, `statutory_leave_requirements.rs`, `termination_requirements.rs`, `verification.rs`, `working_time_requirements.rs`. Importing them does not create a workforce record, grant access or execute an effect. Expose each previously verified child interface only in its declared role: `collective_bargaining_requirements.rs`, `effective_date_resolution.rs`, `employee_privacy_requirements.rs`, `employment_law_reference.rs`, `jurisdiction_reference.rs`, `minimum_employment_terms.rs`, `minimum_remuneration_reference.rs`, `minimum_rest_requirements.rs`, `notice_requirements.rs`, `occupational_safety_requirements.rs`, `probation_requirements.rs`, `social_security_reference.rs`, `statutory_leave_requirements.rs`, `termination_requirements.rs`, `working_time_requirements.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized contract, profile and governing terms references
   ↓
Src Jurisdiction Profiles module boundary
   ↓
employment and qualified payroll intake
~~~

# Scalability

No semantic limit is imposed on eligible jurisdiction profiles module surface inputs. Admit work using configured operational budgets, preserve scoped continuations and report incomplete results rather than dropping rows.

# Determinism

Pin authorized scope, employment and assignment, time basis, cutoff, exact source revision and policy edition. Order stable scoped IDs and reconcile original operation identity; no ambient current date or source replacement may rewrite a verified result.

# Resource safety

Use safe Rust and checked exact amounts through Common. Bound memory, duration and I/O; cancel cooperatively. Reduce protected worker and candidate data at source and release local guards before independent owner lookup.

# Errors

Return `TermsUnavailable`, `ContractConflict`, `JurisdictionUnresolved`, `BudgetExceeded` where applicable. Missing evidence and uncertain outcomes do not become zero, authorized or posted.

# Serialization

Version `ContractRef`, `WorkerId`, `TermsEdition`, `WorkerCategory`, `EffectiveInterval`, `JurisdictionRef`, `AcceptanceRef`. Keep explicit duration/zone, stable scoped subjects, exact amounts with currency where relevant, and independent receipt categories; distinguish absent, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. A fixed-term contract extension is offered but not accepted. The previous effective end remains operative, and a pending offer cannot qualify worked time under the later period. In a synthetic composition fixture, import each previously qualified child (`collective_bargaining_requirements.rs`, `effective_date_resolution.rs`, `employee_privacy_requirements.rs`, `employment_law_reference.rs`, `jurisdiction_reference.rs`, `minimum_employment_terms.rs`, `minimum_remuneration_reference.rs`, `minimum_rest_requirements.rs`, `notice_requirements.rs`, `occupational_safety_requirements.rs`, `probation_requirements.rs`, `social_security_reference.rs`, `statutory_leave_requirements.rs`, `termination_requirements.rs`, `working_time_requirements.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
