# LEDGER VERIFICATION BINDING

**Design candidate: Proposed / NotRun.**  
**Trace:** [Pinned master, 162\. Application and kernel integration](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/API-SERVER-DESIGN.md#L4649) · Git blob ae9fabb4f939ca85538a094616fb56fb38a0c451. [Reconciled master](../../../API-SERVER-DESIGN.md) · [Implementation and non-regression gates](../../../../../../review/BATCH-041-IMPLEMENTATION-GATES.md).

## Required behavior

Forward exact ledger cut, proof and scope for authorized owner verification.

## Existing behavior and boundary

The pinned records module documents legacy header and prefixed-path compatibility. Model existing transport separately from proposed typed scope gates, and test both old aliases and genuinely admitted routes before switch. A gateway header alone cannot establish financial commitment. [Baseline evidence](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/records.rs#L1).

This contract adds a requirement or supplies an owner handoff. Before changing an existing interface, keep the admitted identities, exact data, legacy scopes and owner outcomes characterized and map any intentional incompatibility. Read-only or observational steps make no authoritative changes. If this contract has a mutating step, use the existing scoped operation identity and original owner result; pre-handoff refusal causes no effect, and post-handoff uncertainty is not a terminal rejection.

## Acceptance fixture and rejection

Equal balances alone cannot certify verified history.

Exercise the named record or action in a private synthetic profile; capture which owner actually handled it and its scoped pre/post state or observe that it never received a call. Pin the candidate, input generation, and exact operating profile; run negative and compatibility checks before reporting Pass. If the owner/effect is not independently provable, keep qualification closed under the linked gate sequence.


# Ownership

This file owns API representation of a scoped ledger cut, proof reference and independent verification request/response.

# Does not own

This file does not own Proof generation or verification algorithms, assertion of completeness without owner evidence, financial posting, or access authorization.

# Invariants

Do not treat numerical balance equality as history verification. Scope and cut identity must match proof and verification result; unsupported proof versions remain unqualified.

# Integration

```text
API admitted ledger verification request
    ↓
API ledger verification binding
    ↓
authoritative verification service
```

# Scalability

No semantic limit is imposed on ledger cuts or proof references; finite configured execution budgets may defer work but cannot change its meaning.

# Determinism

Same cut, scope, proof reference, and verifier revision identify the same verification attempt; never substitute a different cut.

# Resource safety

Bound in-flight proofs and response pages with explicit budgets; avoid logging proofs or unrelated record information. Cancel safely without claiming verified status.

# Errors

Distinguish missing evidence, cut mismatch, unsupported version, verifier unavailable, and verifier-reported failure.

# Serialization

Versioned request includes Book reference, exact cut identity, proof version/reference and verifier revision; outcome includes evidence reference and typed qualification.

# Testing

NotRun: two synthetic cuts share the same balances but different history identities; proof for cut A cannot qualify cut B. Missing independent proof leaves B unverified.
