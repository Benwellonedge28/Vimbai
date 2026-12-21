# Independent verification of audit conclusions

**Design only; NotRun.** Named by [Audit master §110](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4120-L4136). Preserve existing audit records and source custody. A second review is not a second ledger, general access grant, guarantee of compliance, or change to an issued result.

An independently authorized verifier receives the minimal evidence package: engagement and assertion, source artifact identities/versions, admitted snapshot and coverage, named verification procedure/version, expected invariant, original observations, and exact referee scope. A comparison must have independent inputs or oracle. Different wrappers over the same unchecked output do not count as independence. Source authorization and cryptographic validity must be checked separately from analytical sufficiency.

| Review outcome | Condition | What can be claimed |
|---|---|---|
| Supported for the named check | Required evidence and source authority match; a qualified independent check agrees within the exact scope | The stated assertion for that reviewed cut and method only. |
| Contradicted | Independent authoritative result differs | Preserve both results and the first meaningful difference; trigger review, do not overwrite history. |
| Incomplete | Missing custody, population coverage, provider proof, or independent oracle | No conclusion, even if obtained rows look correct. |
| Denied | Current purpose, tenant/Book grant or disclosure requirement not satisfied | No sensitive output and no inference from the refusal about another scope. |

A verifier cannot amend financial entries, approve an unauthorized remediation or release evidence simply because it passed a checksum. Version conclusions; an approved correction or withdrawal supersedes the reference rather than deleting original evidence. When a validation provider is revoked or an input revision changes, require independently authorized re-verification before a new claim.

**Acceptance:** use a frozen synthetic cut with one independently derived expected value; then remove required coverage while leaving visible totals unchanged. The first may qualify, the second is Incomplete. Compare independently authenticated source identities; identical bytes from an unauthorized scope do not permit review. Report NotRun until actual current target and owner artifacts exist.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns independent reproduction results.

# Does not own

This file does not own independent Book access, external settlement or ledger effects outside its scope.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:267` (`pub fn audit_report(`): The engagement report function counts finding statuses to produce a summary.

Revision 54 source observation at 2187ba166dcc (blob aafe19e0c1fe5d34309965b8fde7e813bd876d38): The design distinguishes independent verification of conclusions.
Proposed protected behavior: Require verifier provenance independent from report producer; return reproduced calculations, intact bytes and complete cut as separate findings.

Reconciliation rule: Record independent review outcome against exact engagement and report edition; report generation and verification must not collapse into one state.

# Integration

```text
authorized scoped source evidence
   ↓
independent reproduction results
   ↓
qualified assurance and reporting consumers
```

# Scalability

No semantic limit is imposed on evidence units or historical editions. Charge explicit resource budgets.

# Determinism

Freeze versioned assumptions, scope, units and stable ordering.

# Resource safety

Use bounded Safe Rust and do not hold mutation locks while waiting for other owners.

# Errors

Distinguish refused, incomplete, stale, unsupported and unknown effect.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

# Testing

File-specific proposed acceptance (NotRun): Mock report R1 rendered and R2 independently reviewed; even where both show identical finding count, only R2 has verified review evidence.

Proposed acceptance IDs ASX03, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]