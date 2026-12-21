<!-- Diagnostics / conflict error; planned design only, no implementation claimed. -->

# Ownership

This file owns the conflict error contract for Tenancy `diagnostics`. The planned target `src/diagnostics/conflict_error.rs` appears in the [pinned master](../../TENANCY-DESIGN.md) at source line 1494.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol. No protected effect is executed here.

# Invariants

Events expose exact committed lifecycle facts only to eligible consumers; transport receipt and diagnostic visibility confer no access grants. For conflict error, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Incomplete replica views do not imply absence or deletion. This is limited to administrative identifiers, evidence, read models and history. No membership, role, permission, or device state can be issued or changed here.

# Integration

~~~text
committed tenant changes and sanitized fixture metadata
   ↓
Diagnostics / conflict error
   ↓
scoped observability and verification
~~~

# Scalability

No semantic limit is imposed on eligible conflict error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ScopeDenied`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `event_id`, `source_revision`, `access_ref`, `receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/diagnostics/conflict_error.rs, use an isolated fixture for this contract: For conflict error, distinguish duplicate from divergent revision and keep all competing evidenced variants until approved resolution. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
