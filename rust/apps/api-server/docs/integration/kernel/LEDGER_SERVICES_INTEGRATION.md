# LEDGER SERVICES INTEGRATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 162\. Application and kernel integration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4647) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../../../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Use consumer-neutral lookup/reconciliation without confusing diagnostics and posting.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

A within-tolerance report does not make unequal journal lines valid.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns API handoff of consumer-neutral operation lookup, reconciliation request and returned evidence references.

# Does not own

This file does not own Ledger Services posting coordination, Ledger Core validation, accounting policy or independent verification of financial evidence.

# Invariants

Diagnostics, reconciliation observations and durable posting receipts are distinct types. A match within a reporting tolerance must not qualify a financially unequal journal. Unknown operation outcome resolves by original identity.

# Integration

```text
API scoped lookup or reconciliation request
    ↓
API Ledger Services integration
    ↓
Ledger Services consumer-neutral endpoint
```

# Scalability

No semantic limit is imposed on reconciliation result count or pending original operation references; finite configured execution budgets may defer work but cannot change its meaning.

# Determinism

Stable pagination is bound to a snapshot and tie-breaker; replay uses the same Book and operation identity.

# Resource safety

Stream reconciliation observations; cap pending requests by configurable resource budgets without dropping unresolved operations.

# Errors

Differentiate absent owner result, incomplete evidence, owner unavailable and known terminal outcome. Never treat a timeout as rejection.

# Serialization

Versioned envelope includes original scoped request identity, observation class, evidence reference, owner revision and outcome type; receipt reference separate from diagnostics.

# Testing

NotRun: synthetic reconciliation observations differ by one cent but fall inside reporting tolerance; no journal validity or posted receipt is inferred. Lost owner reply resolves on original operation lookup.
