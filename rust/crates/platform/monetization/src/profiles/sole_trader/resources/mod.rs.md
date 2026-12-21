<!-- Resources module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the profiles / sole trader / resources module surface contract for Monetization `profiles/sole_trader/resources`. The pinned owner design declares `src/profiles/sole_trader/resources/mod.rs` at line 744.

# Does not own

This file does not own member funds, customer Book records, identity, roles, accounting recognition, payment processing or Ledger Core posting.

# Invariants

Plans are profile-scoped data; preserve stable plan and Book IDs without hardcoding a consumer. Personal Basic provides local records, essential statements, backup and export, not budgeting, analysis or managed cloud. Expose the mapped local interfaces: `computation.rs`, `storage.rs`, `synchronisation.rs`. Importing has no payment, authority, activation or execution side effects. Verify these unchanged named child design contracts: `computation.rs`, `storage.rs`, `synchronisation.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
approved Book profile and plan catalogue
   ↓
Resources module composition
   ↓
book-scoped commercial choice and Capabilities
~~~

# Scalability

No semantic limit is imposed on eligible profiles / sole trader / resources module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileUnknown`, `PlanNotOffered`, `CatalogueStale`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `book_id`, `plan_id`, `catalogue_edition`, `capability_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. With Household active show only its offers; switching to Personal Basic does not present Household prices or activate budgeting or cloud backup. Exercise `computation.rs`, `storage.rs`, `synchronisation.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
