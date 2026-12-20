<!-- Src Partners Classifications module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named classifications module interfaces, including `active_partner.rs`, `corporate_partner.rs`, `custom_partner_class.rs`, `dormant_partner.rs`, `general_partner.rs`, `incoming_partner.rs`, `limited_partner.rs`, `managing_partner.rs`, `nominal_partner.rs`, `outgoing_partner.rs`. The pinned owner design declares `src/partners/classifications/mod.rs` at line 633.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Registration, economic interest and permission to act are independent. Amendments must carry effective dates and approval evidence; overlapping terms are escalated. Expose the mapped local interfaces: `active_partner.rs`, `corporate_partner.rs`, `custom_partner_class.rs`, `dormant_partner.rs`, `general_partner.rs`, `incoming_partner.rs`, `limited_partner.rs`, `managing_partner.rs`, `nominal_partner.rs`, `outgoing_partner.rs`. Merely importing the module performs no persistence, notification or payment. Expose each previously verified child interface only in its declared role: `active_partner.rs`, `corporate_partner.rs`, `custom_partner_class.rs`, `dormant_partner.rs`, `general_partner.rs`, `incoming_partner.rs`, `limited_partner.rs`, `managing_partner.rs`, `nominal_partner.rs`, `outgoing_partner.rs`. Importing the group dispatches no work.

# Integration

~~~text
accepted agreement edition and verified party roles
   ↓
Src Partners Classifications module boundary
   ↓
partnership registry and authority review
~~~

# Scalability

No semantic limit is imposed on eligible partners / classifications module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AgreementEditionConflict`, `RoleUnverified`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `agreement_id`, `edition`, `effective_interval`, `partner_role`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A partner holds 30 percent economic interest but has no current Book grant. The interest remains reportable by an authorized viewer and the partner receives no access. In a synthetic composition fixture, import each previously qualified child (`active_partner.rs`, `corporate_partner.rs`, `custom_partner_class.rs`, `dormant_partner.rs`, `general_partner.rs`, `incoming_partner.rs`, `limited_partner.rs`, `managing_partner.rs`, `nominal_partner.rs`, `outgoing_partner.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
