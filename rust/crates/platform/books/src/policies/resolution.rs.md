<!-- Policies / resolution; planned design only, no implementation claimed. -->

# Ownership

This file owns the resolution contract for Books `policies`. The planned target `src/policies/resolution.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 704.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No crypto implementation, protected execution or repository change.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For resolution, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Incomplete replica views do not imply absence or deletion. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

# Integration

~~~text
authorized Book creation context and profile catalogue
   ↓
Policies / resolution
   ↓
Authorized internal Book status or evidence consumer; source context: Book registry and consuming applications
~~~

# Scalability

No semantic limit is imposed on eligible resolution work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** On isolated Book fixtures verify personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For resolution, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Incomplete replica views do not imply absence or deletion. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

## As built, 2027-01-02

Built in `resolution.rs`. Tested by `divergent_records_are_both_kept`.
