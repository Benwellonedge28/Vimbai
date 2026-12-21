# Implementation handoff — regulatory
Baseline a8b5ac33941a5a008718c45c6771f0d78de503d3 (previous verified inspection; not refreshed in this handoff).
Status: engineering candidate, not D4/R5 or legal approval. Root is declarative; no Cargo package.

## Work packages (ordered)
| ID | Owner | Work | Exit evidence |
|---|---|---|---|
| P01 | Regulatory governance | Review inventory; consolidate canonical IDs and aliases; approve schemas | signed ownership decision; no duplicate canonical records |
| P02 | common/jurisdiction + catalog | Resolve jurisdiction, authority, entity and capability references through authoritative registries | unknown references rejected; no local identity registry |
| P03 | Regulatory governance + legal reviewer | Zimbabwe assessment using official sources, effective dates and evidence | reviewed determinations, actual licences where required; no assumed permission |
| P04 | domains/compliance | Correct empty-register score and invalid status mutation; map corporate obligation references | regression tests; no review timestamp mutation on invalid input |
| P05 | platform/reference-data | Validate and distribute immutable manifest packages; atomic activation; sequence and revocation handling | malformed, stale, rollback and compromised signer tests |
| P06 | platform/capabilities | Resolve approved activity scope against authoritative context | deny/indeterminate on missing prerequisites; unrelated lawful access preserved |
| P07 | platform/monetization | Combine entitlement with capability result, never override restrictions | paid entitlement cannot enable prohibited activity |
| P08 | domains/security + platform/access-control | Verify trust, signer roles, separation of duties and access | independent approval and signature verification tests |
| P09 | platform/offline-sync + runtime | Apply activity-specific freshness, reconnection and atomic snapshot requirements | offline expiry, concurrent update, recovery tests |
| P10 | workflow, automation, events, reporting | Assign reviews, renewals and monitoring; evidence links | idempotent notifications, audit trail, missed deadline detection |
| P11 | infrastructure + audit | CI, recovery, deployment constraints and independent verification | end-to-end test evidence and release approval |
| P12 | Regulatory governance | Expand country packages only after reviewed assessments | jurisdiction-by-jurisdiction clearance |

## Normative integration contract
Inputs: operating entity, resolved jurisdiction set, capability, customer class, deployment, distribution channel, trusted time and verified policy snapshot. Missing scope is indeterminate, never wildcard. Output: permitted, conditional, prohibited, restricted or indeterminate plus reason codes, evidence and policy revision. Exempt is a legal determination, not unconditional runtime permission. Conditions must be independently satisfied. All applicable jurisdictions must be evaluated; unresolved conflict is indeterminate. A known prohibition or revocation blocks affected operations. Existing lawful record access is evaluated separately. Monetization and security are independent mandatory gates. No policy mutates ledger entries.

Reference-data owns atomic activation, durable monotonic sequence per trust scope, revocation and signature checks using existing security primitives. Reject unknown schema versions, unresolved references, invalid effective intervals, unapproved records and missing dependencies. Do not treat JSON schema validation as cryptographic verification. Approval and signature references must resolve to independently verified evidence. Offline freshness is per activity; unknown revocation after disconnect cannot be ruled out. Trusted time uncertainty must restrict operations requiring current verification. Recovery must not roll back revocation state.

## File inventory implementation rules
The original 37,567 paths remain the planning inventory, not a mandate to commit empty files. Materialize only approved data and needed documentation. README defines scope; requirements files contain canonical IDs or references; indexes are derived; acceptance criteria specify test IDs and evidence. Country indexes must not duplicate global canonical records. Sensitive records stay outside Git. Schema files in this package are initial structural contracts; their field names and types require reconciliation with existing Rust types before integration. YAML may be parsed into JSON data model with duplicate keys rejected. No arbitrary executable expressions.

## Release gates
No production activation until source authenticity, legal review, schema and semantic validation, signature verification, scope and dependency resolution, revocation, offline handling, recovery, non-duplication and independent assurance pass. No fabricated legal records. No real authorization included. D4/R5 remain targets.

## Validation
The schema and fixture validation performed on the source archive is recorded in VERIFICATION-RESULTS.txt. Import verification is recorded in IMPORT-NOTES.md. The original external Python utility is not included in the repository because AGENTS.md prohibits Python. Implement the equivalent verification through existing Safe Rust tooling when integrating the schemas: check every schema against JSON Schema Draft 2020-12, validate the draft authorisation fixture successfully, and reject the invalid approved authorisation fixture with format validation enabled. This does not verify real signatures, legal applicability, or cross-crate integration.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [regulatory/IMPLEMENTATION-HANDOFF.md:3](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/regulatory/IMPLEMENTATION-HANDOFF.md#L3).

Observed source: The pinned handoff explicitly identifies its status as an engineering candidate and enumerates distinct work-package exit evidence.

Required boundary: Each handoff package retains its own owner, result edition and independently supplied evidence reference. A schema review, planned legal review or static validation result is not a qualified release decision; owner review remains unresolved.

**File-specific proposed acceptance (NotRun):** Synthetic P01 has a design review reference and P03 has no legal reviewer evidence. Display P01 as design review recorded and P03 as unverified; neither package nor the combined handoff receives production or legal approval. NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns regulatory adoption and verification boundary.

## Does not own

This file does not own effects or source facts outside this lane; a computed or UI status cannot grant regulatory authority, file a return, settle funds or post a journal.

## Invariants

Revision 60 source observation at 2187ba166dcc (blob 9067d2db62a7f7c472c56f04c94c7e8fb4a75f28): The pinned repository has a separate handoff for regulatory artifacts.
Proposed qualified behavior: Require versioned owner approval, source authenticity, current entity/scope and qualified integration checks before activation; don't claim a jurisdiction ready from file existence.

## Integration

```text
authorized tax scope, rule or receipt evidence
   ↓
regulatory adoption and verification boundary
   ↓
qualified determination, filing or Accounting consumers
```

## Scalability

No semantic limit is imposed on tax profiles, eligible periods or historical editions. Use explicit budgets, continuation and no silent truncation.

## Determinism

Pin version, unit, policy, effective dates and stable ordering.

## Resource safety

Use Safe Rust, bounded reads, checked arithmetic and scoped cancellation.

## Errors

Distinguish incomplete, unknown, refused and stale authority.

## Serialization

Encode versioned rule, fact and edition identity, exact units and effective cut, and keep observed, calculated and posted states distinguishable.

## Testing

Proposed acceptance IDs TFX12, TFX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
