# INTEGRITY MODEL

**Proposed design · NotRun.** [Pinned master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md), §110. No replacement, code or runtime claim.

## Design boundary

Treat byte identity, sequence continuity, signer trust and evidence quality as separate proof. Compare with independently trusted checkpoint; preserve signer generation through rotation.

## Acceptance and refusal

A valid prefix cannot prove complete history. If the expected terminal checkpoint cannot be verified, report incomplete or invalid, not a shorter complete trail.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/domains/audit/AUDIT-DESIGN.md:4126](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L4126).

Observed source: Master explicitly declares this owner-local integrity narrative. Existing document distinguishes byte identity from complete history; proposed archive adds scope and separate receipt classes.

Required boundary: An ordinary audit report's evidence index preserves each source record reference and review edition, but matching metadata does not establish complete history. Keep missing external conclusion separate from the evidence list.

**File-specific proposed acceptance (NotRun):** Given ordinary stationery invoice review index expecting three document references and two received, reader displays observed two, incomplete coverage and no qualified final report even if both received references were individually reviewed.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns distinct proof of identity and completeness.

## Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

## Invariants

Revision 54 source observation at 2187ba166dcc (blob 3e92d1d0a78edcd833e27fa0f8c83ee03c13165a): The design already distinguishes byte identity, signer trust and continuity.
Proposed protected behavior: Store expected terminal receipt with authority and archival generation; trusted rotation maps generations without invalidating earlier proof; unknown trust stops qualification.

## Integration

```text
authorized scoped source evidence
   ↓
distinct proof of identity and completeness
   ↓
qualified assurance and reporting consumers
```

## Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

## Determinism

Freeze versioned assumptions, scope, units and stable ordering.

## Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

## Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

## Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

## Testing

Proposed acceptance IDs ASX03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
