<!-- Src Partners Rights interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capital_entitlement.rs`, `information_rights.rs`, `management_rights.rs`, `profit_entitlement.rs`, `residual_asset_rights.rs`, `voting_rights.rs`, `withdrawal_rights.rs`. The pinned owner design declares `src/partners/rights/mod.rs` at line 646.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Registration, economic interest and permission to act are independent. Amendments must carry effective dates and approval evidence; overlapping terms are escalated. Expose the mapped local interfaces: `capital_entitlement.rs`, `information_rights.rs`, `management_rights.rs`, `profit_entitlement.rs`, `residual_asset_rights.rs`, `voting_rights.rs`, `withdrawal_rights.rs`. Merely importing the module performs no persistence, notification or payment. Verify the declared composition of these previously qualified child contracts: `capital_entitlement.rs`, `information_rights.rs`, `management_rights.rs`, `profit_entitlement.rs`, `residual_asset_rights.rs`, `voting_rights.rs`, `withdrawal_rights.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
accepted agreement edition and verified party roles
   ↓
Src Partners Rights interface composition
   ↓
partnership registry and authority review
~~~

# Scalability

No semantic limit is imposed on eligible partners / rights module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AgreementEditionConflict`, `RoleUnverified`, `AuthorityMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `agreement_id`, `edition`, `effective_interval`, `partner_role`, `authority_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A partner holds 30 percent economic interest but has no current Book grant. The interest remains reportable by an authorized viewer and the partner receives no access. For this module, compare closure over `capital_entitlement.rs`, `information_rights.rs`, `management_rights.rs`, `profit_entitlement.rs`, `residual_asset_rights.rs`, `voting_rights.rs`, `withdrawal_rights.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
