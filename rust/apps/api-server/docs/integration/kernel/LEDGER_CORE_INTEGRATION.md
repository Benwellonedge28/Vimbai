# LEDGER CORE INTEGRATION

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 162\. Application and kernel integration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4646) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../../../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Preserve Ledger Core sole authority, exact balanced lines and typed posting scope.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

One-cent unequal lines cannot qualify posting.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns Typed API handoff to the authoritative Ledger Core validation boundary.

# Does not own

This file does not own Money arithmetic implementation, journal validation or append, access policy, receipt issuance, or accounting semantics.

# Invariants

Keep Book and currency scope, exact line values and operation identity intact; do not round or adjust an unequal journal at the API. Legacy aliases cannot bypass the typed validation contract.

# Integration

```text
admitted journal request
    ↓
API Ledger Core integration
    ↓
Ledger Core validation interface
```

# Scalability

No semantic limit is imposed on journal line count or exact monetary scale; finite configured execution budgets may defer work but cannot change its meaning.

# Determinism

The same input sequence and owner version yield the same validation request identity; preserve line ordering and exact typed amounts.

# Resource safety

Stream or page large validation inputs within explicit resource budgets; do not silently omit lines. Cancellation before successful handoff conveys no owner effect.

# Errors

Separate malformed input, mismatched scope, invalid journal, resource exhaustion and ambiguous handoff outcome.

# Serialization

Versioned request includes Book ID, operation ID, currency and exact line amount representation, line IDs/order and schema revision. No floating point rounding.

# Testing

NotRun: a synthetic USD journal has debit 1.01 and credit 1.00. Owner rejects unequal lines; API does not adjust or report committed. Equal lines alone still do not prove posting.
