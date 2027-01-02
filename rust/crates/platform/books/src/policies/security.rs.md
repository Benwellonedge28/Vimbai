<!-- Policies / security; planned design only, no implementation claimed. -->

# Ownership

This file owns the security contract for Books `policies`. The planned target `src/policies/security.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 698.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No crypto implementation, protected execution or repository change.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For security, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

# Integration

~~~text
authorized Book creation context and profile catalogue
   ↓
Policies / security
   ↓
Authorized internal Book status or evidence consumer; source context: Book registry and consuming applications
~~~

# Scalability

No semantic limit is imposed on eligible security work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** On isolated Book fixtures verify personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For security, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. For shared profile rules test each selected descriptor: Personal, Household, Community, Hustle, Sole Trader and Company; unknown legacy descriptors remain unresolved.

## As built, 2027-01-02

Built in `security.rs`. Tested by `only_a_current_decision_gives_authority`.
