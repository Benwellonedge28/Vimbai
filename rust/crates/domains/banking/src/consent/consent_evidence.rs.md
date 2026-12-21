# Ownership

This file owns consent evidence for Banking.

Exact owning design pin: [rust/crates/domains/banking/BANKING-DESIGN.md:1141](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/banking/BANKING-DESIGN.md#L1141).

# Does not own

This file does not own bank payment initiation, posting, external settlement authority or Treasury availability policy.

# Invariants

Planned module, absent at the pin. BANKING-DESIGN.md line 1141 specifies src/consent/consent_evidence.rs.

Required behavior: Retain minimized grant/revocation reference, checked instant and permitted field categories; no credential material in witness.

**File-specific invariant:** File-specific design boundary preserves opaque supplied bank consent review reference and exact request/scope edition, not permission issuance or banking operation. Keep independent original record scope, evidence reference and documentary coverage; a read fixture cannot establish external authority or financial effect.

# Integration

```text
authorized Banking observation, requested statement or scoped cashbook evidence
   ↓
consent evidence for Banking
   ↓
authorized reconciliation or Treasury consumer
```

# Scalability

No semantic limit is imposed on admitted observations, historical revisions, native-currency pockets or scoped scenarios. Page by stable key and enforce explicit configurable budgets.

# Determinism

Freeze exact scope, versions, evidence cuts, ordering and numeric policy. Replays cannot change authorized identities or amounts.

# Resource safety

Use Safe Rust only. Page or stream bounded data, use checked accounting, release scratch on cancellation and retain verified checkpoints.

# Errors

Distinguish invalid, unauthorized, unsupported, stale, partial and unknown. Do not report an unexecuted effect or expose protected methods or data.

# Serialization

Version persisted or transferred records and bind canonical scope, cut, exact units/currencies and owner receipts. Minimize disclosure and never serialize credentials.

# Testing

BT77-08 (NotRun): Revoke feed consent after staging a page and before its commit. Expected: Do not activate the staged page under revoked authority; keep authorized audit history and clear transient secrets.


---



### Revision 77: Consent Evidence For Banking

**Planned; NotRun.** `src/consent/consent_evidence.rs` is absent from `2187ba166dcc`. See [BANKING-DESIGN.md](../../BANKING-DESIGN.md), pinned blob `5601247e722108249673ec253c9aca5752205055`, line 1141.

Retain minimized grant/revocation reference, checked instant and permitted field categories; no credential material in witness.

Acceptance: BT77-08 (NotRun): Revoke feed consent after staging a page and before its commit. Expected: Do not activate the staged page under revoked authority; keep authorized audit history and clear transient secrets.

**File-specific proposed acceptance (NotRun):** Two synthetic consent references share label but distinct scope IDs and review pointer coverage; reader preserves both metadata without credentials or access grant.

Original acceptance trace: `BT77-08`. This is design qualification only; execution and owner acceptance remain NotRun.
