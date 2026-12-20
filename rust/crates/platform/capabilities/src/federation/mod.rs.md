<!-- Src Federation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `advertised_capabilities.rs`, `contract_negotiation.rs`, `disclosure_policy.rs`, `federation_reference.rs`, `peer_descriptor.rs`, `reconciliation.rs`, `revocation.rs`, `sovereignty_constraints.rs`, `trust_evidence.rs`. The pinned owner design declares `src/federation/mod.rs` at line 1781.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. Expose the mapped local interfaces: `advertised_capabilities.rs`, `compatibility.rs`, `contract_negotiation.rs`, `disclosure_policy.rs`, `federation_reference.rs`, `peer_descriptor.rs`, `reconciliation.rs`, `revocation.rs`, `sovereignty_constraints.rs`, `trust_evidence.rs`. Importing has no payment, authority, activation or execution side effects. Verify the declared composition of these previously qualified child contracts: `advertised_capabilities.rs`, `contract_negotiation.rs`, `disclosure_policy.rs`, `federation_reference.rs`, `peer_descriptor.rs`, `reconciliation.rs`, `revocation.rs`, `sovereignty_constraints.rs`, `trust_evidence.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Src Federation interface composition
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible federation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A registered internal task accepts a request then loses its reply; resolve original operation using owner evidence, not success by transport or repeat effect. For this module, compare closure over `advertised_capabilities.rs`, `contract_negotiation.rs`, `disclosure_policy.rs`, `federation_reference.rs`, `peer_descriptor.rs`, `reconciliation.rs`, `revocation.rs`, `sovereignty_constraints.rs`, `trust_evidence.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
