<!-- Extensions / schema extension contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the schema extension contract contract for Wire `extensions`. The planned target `src/extensions/schema_extension_contract.rs` appears in the [pinned master](../../WIRE-DESIGN.md) at source line 2872.

# Does not own

This file does not own network routing, application authorization, execution, recognition, data source authority, cash movement or ledger posting. No protected effect is executed here.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. For schema extension contract, qualify declared version, type and configured input budget before materialization. Follow the approved codec, preserve unsupported states, and never accept partial capture as complete. A versioned encoding or recorded status is not transport, authorization, delivery, or proof of an owner side effect.

# Integration

~~~text
versioned owner facts and isolated fixture inputs
   ↓
Extensions / schema extension contract
   ↓
registered interoperable and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible schema extension contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/extensions/schema_extension_contract.rs, use an isolated fixture for this contract: For schema extension contract, qualify declared version, type and configured input budget before materialization. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
