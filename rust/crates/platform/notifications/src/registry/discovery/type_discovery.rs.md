<!-- Registry / type discovery; planned design only, no implementation claimed. -->

# Ownership

This file owns the type discovery contract for Notifications `registry/discovery`. The planned target `src/registry/discovery/type_discovery.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 493.

# Does not own

This file does not own domain action, publication approval, financial processing or authorization grants. Only qualified sender/provider evidence can support an external delivery outcome. No protected effect is executed here.

# Invariants

Separate notice, per-recipient inbox record and delivery effect. Validate current category/route edition and retain consent and compatibility boundaries; a legacy sent inbox copy does not prove external delivery. Carry type discovery with the exact qualified registry / discovery record. Do not infer another scope, source revision or owner outcome. This record only describes qualified local inbox or preference history. It does not send, queue, route or resume any message.

# Integration

~~~text
qualified request, notice definitions and historical records
   ↓
Registry / type discovery
   ↓
versioned notification and inbox services
~~~

# Scalability

No semantic limit is imposed on eligible type discovery work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SchemaUnavailable`, `CategoryConflict`, `MigrationBlocked`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `Scope`, `OriginRef`, `SchemaEdition`, `Category`, `RecipientRef`, `LegacyStatus`, `Version`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/registry/discovery/type_discovery.rs, use an isolated fixture for this contract: Carry type discovery with the exact qualified registry / discovery record. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
