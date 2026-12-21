<!-- Wire federation representation verification; planned design only, no implementation claimed. -->

# Ownership

This file owns the federation representation verification contract for Wire `federation_binding`. The planned target `src/federation_binding/federation_representation_verification.rs` appears in the pinned master at source line 2673.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting; no action dispatch, authority change, live mutation or financial effect.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. For federation representation verification, bind the federation binding record to approved scope, version and original evidence. A typed attachment or request is data, never an authorization or command.

# Integration

~~~text
versioned owner facts and isolated fixture inputs
   ↓
Wire federation representation verification
   ↓
registered interoperable and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible federation representation verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An event subscriber acknowledges delivery but no independent application evidence exists. Wire reports delivered-to-transport and not applied, without a duplicate issue. Separately verify this federation representation verification read model reports unavailable rather than making an unqualified owner result appear complete.
