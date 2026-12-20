<!-- Events Reconciliation module composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the migration / events reconciliation module surface contract for Webhooks `migration/events_reconciliation`. The pinned owner design declares `src/migration/events_reconciliation/mod.rs` at line 1861.

# Does not own

This file does not own event occurrence, business processing, permissions, cryptographic primitives, payment or ledger posting.

# Invariants

Preserve redacted access-controlled evidence without retaining unnecessary private payloads. Reject invalid migration links; distinct unknown/failed/skipped fixture results never become pass. Expose the mapped local interfaces: `bus_delivery_mapping.rs`, `bus_subscription_mapping.rs`, `duplicate_delivery_prevention.rs`, `external_subscription_migration.rs`. Importing does not call a provider, dispatch delivery or apply effects. Verify these unchanged named child design contracts: `bus_delivery_mapping.rs`, `bus_subscription_mapping.rs`, `external_subscription_migration.rs`. This composition does not create a new owner or promote a partial result.

# Integration

~~~text
sanitized operational data and bounded queue state
   ↓
Events Reconciliation module composition
   ↓
webhook operators and verification consumers
~~~

# Scalability

No semantic limit is imposed on eligible migration / events reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `QueueBudgetExceeded`, `MigrationMismatch`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `queue_scope`, `retention_class`, `provider_status`, `fixture_edition`, `checkpoint`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fill one tenant queue with synthetic messages. Record a scoped pressure outcome without erasing durable records or blocking another tenant; do not contact live recipients. Exercise `bus_delivery_mapping.rs`, `bus_subscription_mapping.rs`, `external_subscription_migration.rs` with an isolated module reader: require the same scoped results as the child fixtures and leave unavailable prerequisites incomplete. Import alone causes no source write.
