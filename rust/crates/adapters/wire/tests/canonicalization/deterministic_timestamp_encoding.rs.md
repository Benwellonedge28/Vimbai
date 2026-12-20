<!-- Deterministic timestamp encoding scoped evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns the deterministic timestamp encoding verification fixture for Wire `tests/canonicalization`. The pinned owner design declares `tests/canonicalization/deterministic_timestamp_encoding.rs` at line 3146.

# Does not own

This file does not own network routing, application authority, downstream processing, or posting.

# Invariants

No arbitrary commands, movements, external calls or permission changes arise from a DTO. Transport receipt remains separate from receiver processing or business effects. Use isolated synthetic deterministic timestamp encoding fixtures and compare exact typed values, scope and completeness. Malformed fixtures check defensive rejection only; never call real providers or exercise a live target.

# Integration

~~~text
versioned owner facts and isolated fixture inputs
   ↓
Deterministic timestamp encoding scoped evidence
   ↓
registered interoperable and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible deterministic timestamp encoding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DestinationUnqualified`, `RecipientRevoked`, `ReceiverUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `subscription_ref`, `fixture_ref`, `correlation_id`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Compare an offset timestamp and its matching UTC instant under the pinned time rule; retain source offset context separately.
