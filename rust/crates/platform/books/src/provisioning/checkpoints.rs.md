<!-- Provisioning / checkpoints; planned design only, no implementation claimed. -->

# Ownership

This file owns the checkpoints contract for Books `provisioning`. The planned target `src/provisioning/checkpoints.rs` appears in the [pinned master](../../BOOKS-DESIGN.md) at source line 732.

# Does not own

This file does not own organisation authority, identity, role grants, ledger posting, Accounting rules, pricing or replication transport. No crypto implementation, protected execution or repository change.

# Invariants

Personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For checkpoints, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting. Verified historic evidence is not current access or authority; keep restored history read-only until separate authoritative checks.

# Integration

~~~text
authorized Book creation context and profile catalogue
   ↓
Provisioning / checkpoints
   ↓
Authorized internal Book status or evidence consumer; source context: Book registry and consuming applications
~~~

# Scalability

No semantic limit is imposed on eligible checkpoints work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `LegacyMappingAmbiguous`, `CapabilityUnavailable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `book_type_id`, `profile_edition`, `legacy_tier`, `owner_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** On isolated Book fixtures verify personal, Household, Community, Hustle, Sole Trader and Company use one Book engine and stable type IDs. Preserve Group, Business and Nonprofit records and distinguish legacy wire tier from new profile; missing or unknown types are unresolved, never Personal by default. For checkpoints, bind original scoped identity and durable evidence; resume only the qualified range or operation. Transport acknowledgment never proves business application or posting. A violating edition or mismatched scoped identity cannot change an existing authoritative owner record. Verified historic evidence is not current access or authority; keep restored history read-only until separate authoritative checks.

## As built, 2027-01-02

Built in `checkpoints.rs`. Tested by `a_retry_skips_steps_with_receipts_only`.
