<!-- Books validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the validation contract for Books `provisioning`. The planned target `src/provisioning/validation.rs` appears in the pinned master at source line 730.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For validation, bind the provisioning record to a stable scoped reference and effective edition; separate the planned, applied and independently verified states.

# Integration

~~~text
authorized Book creation context and profile catalogue
   ↓
Books validation
   ↓
Book registry and consuming applications
~~~

# Scalability

No semantic limit is imposed on eligible validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Create fixtures for all six launch profiles. Keep Hustle separate from Sole Trader; legacy Business with ambiguous intent stays unresolved, and legacy Nonprofit is preserved instead of relabelled. Separately verify this validation read model reports unavailable rather than making an unqualified owner result appear complete.

## As built, 2027-01-02

Built in `validation.rs`. Tested by `a_request_without_an_operation_is_refused`.
