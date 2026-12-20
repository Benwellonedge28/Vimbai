<!-- Tenancy membership error; planned design only, no implementation claimed. -->

# Ownership

This file owns the membership error contract for Tenancy `diagnostics`. The planned target `src/diagnostics/membership_error.rs` appears in the pinned master at source line 1488.

# Does not own

This file does not own authentication, Book containers, ledger posting, general policy evaluation, commercial entitlement or replication protocol; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Events expose exact committed lifecycle facts only to eligible consumers; transport receipt and diagnostic visibility confer no access grants. For membership error, pin current role, scope, decision edition and effective interval. Attachments, invitations and restored historical rows can never create new authority; deny outcomes disclose no private metadata.

# Integration

~~~text
committed tenant changes and sanitized fixture metadata
   ↓
Tenancy membership error
   ↓
scoped observability and verification
~~~

# Scalability

No semantic limit is imposed on eligible membership error work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `EvidenceMissing`, `ScopeDenied`, `DeliveryUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `tenant_id`, `event_id`, `source_revision`, `access_ref`, `receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** One queued membership event precedes revocation; recipient checks are repeated at delivery, and the message cannot authorize protected activity. Separately verify this membership error read model reports unavailable rather than making an unqualified owner result appear complete.
