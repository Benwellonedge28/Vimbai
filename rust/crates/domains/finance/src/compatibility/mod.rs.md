<!-- Compatibility module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility module surface contract for Finance `compatibility`. The pinned owner design declares `src/compatibility/mod.rs` at line 2081.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Finance owns advisory plan records only; actor identity and ownership come from independent ports. Use effective dates and stable IDs instead of labels. Expose only the mapped local interfaces: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_calculation_contracts.rs`, `legacy_commands.rs`, `legacy_exports.rs`, `legacy_responses.rs`, `legacy_service_routes.rs`. Importing the module makes no provider call and records no financial effect. Verify these unchanged named child design contracts: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_calculation_contracts.rs`, `legacy_commands.rs`, `legacy_exports.rs`, `legacy_responses.rs`, `legacy_service_routes.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
authorized Book context and independent financial references
   ↓
Compatibility module composition
   ↓
Finance planning and authorized applications
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ScopeMismatch`, `SourceUnavailable`, `UnsupportedEdition`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_id`, `context_revision`, `effective_date`, `observation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Two Books share an account nickname; importing a plan with the wrong original ID fails rather than remapping by name. Exercise `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_calculation_contracts.rs`, `legacy_commands.rs`, `legacy_exports.rs`, `legacy_responses.rs`, `legacy_service_routes.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
