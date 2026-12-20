<!-- Src Compatibility interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_accounting_exports.rs`, `legacy_commands.rs`, `legacy_compliance_exports.rs`, `legacy_planning_exports.rs`, `legacy_rates_exports.rs`, `legacy_responses.rs`, `legacy_service_routes.rs`. The pinned owner design declares `src/compatibility/mod.rs` at line 3210.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

No duplicate effects. Preserve original return/assessment, taxpayer, jurisdiction, currency and exact source. Offline authority is provisional before current qualification; resolve by original ID after uncertain result. Matching totals are not valid migration if taxpayer identifiers differ. Expose mapped local interfaces: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_accounting_exports.rs`, `legacy_commands.rs`, `legacy_compliance_exports.rs`, `legacy_planning_exports.rs`, `legacy_rates_exports.rs`, `legacy_responses.rs`, `legacy_service_routes.rs`. Importing them does not activate policy or perform an external action. Verify the declared composition of these previously qualified child contracts: `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_accounting_exports.rs`, `legacy_commands.rs`, `legacy_compliance_exports.rs`, `legacy_planning_exports.rs`, `legacy_rates_exports.rs`, `legacy_responses.rs`, `legacy_service_routes.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
original scoped operation, policy revision and qualified receipt
   ↓
Src Compatibility interface composition
   ↓
recoverable tax observations and cutover
~~~

# Scalability

No semantic limit is imposed on eligible compatibility module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `OutcomeUnknown`, `MigrationBlocked`, `ScopeRevoked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `Scope`, `Fence`, `ExpectedRevision`, `PackageEdition`, `ReceiptRef`, `Outcome`, `CutoverState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Restore one recorded result after a lost ACK with original ID; no duplicate assessment. A taxpayer-swapped pair with equal totals blocks cutover, preserving legacy records. For this module, compare closure over `compatibility_validation.rs`, `contract_version.rs`, `deprecation.rs`, `legacy_accounting_exports.rs`, `legacy_commands.rs`, `legacy_compliance_exports.rs`, `legacy_planning_exports.rs`, `legacy_rates_exports.rs`, `legacy_responses.rs`, `legacy_service_routes.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
