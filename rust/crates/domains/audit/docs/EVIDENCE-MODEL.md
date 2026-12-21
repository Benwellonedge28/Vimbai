# Audit evidence model

**Proposed design; NotRun.** Implements the documentation requirement in [Audit master §110](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md#L4100-L4130). It supplements the master and leaves the current Audit crate, scoped record behavior and evidence at the pinned source unmodified.

Audit owns engagement evidence, the authorized observation made over it, chain-of-custody metadata, and links to audit assertions. It does not become an alternative store of financial facts, source documents or principal credentials. Prefer scoped immutable references to existing authorities. Copy evidence only when independently justified by retention or verification requirements and approved for the intended audience; preserve provenance and minimize private content.

| Evidence field group | Contract |
|---|---|
| Identity and scope | Immutable evidence identity and version, engagement, purpose, tenant/Book and allowed audience; no inferred cross-Book scope. |
| Origin and observed cut | Owner and artifact reference with exact revision, applicable effective and recorded coordinate, and authoritative receipt where available. Separate “as received” and “verified.” |
| Integrity and custody | Approved digest algorithm, source and observed digests where accessible, custody event and conditions. Integrity proves bytes, not truth, completeness or access. |
| Analytical use | Named assertion, source-coverage basis, competing evidence, permitted projection, reviewer and decision reference. A finding is not a correction of the underlying fact. |
| Retention and supersession | Keep original proof and append superseding/corrective references. Redaction, retention expiry and hold status follow their owning rules; never erase unrelated authoritative accounting history. |

A requested observation must first establish evidence scope and access, then bind the version/cut, then validate bytes and custody, and finally record analytical result or explicit incompleteness. Missing source, denied access and integrity failure are different dispositions. A replay of identical evidence may return the same observation if policy permits; reused identity with different bytes or version needs new authorization or refusal.

**Acceptance:** compare document revision A to B after a finding is filed: the old finding still refers to A and cannot present B as audited. A digest match in the wrong Book cannot grant access. Deliberately missing lineage never yields a complete evidence claim. Keep independent expected result and sanitized owner trace. No evidence state or runtime qualification is implied here.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns versioned evidence envelope and chain of custody.

# Does not own

This file does not own execution in neighboring domains, external certification or publication authorization.

# Invariants

Observed pinned source `rust/crates/domains/audit/src/engagement.rs:184` (`pub fn add_finding(`): The engagement module permits separately recording findings against an engagement record.

Revision 54 source observation at 2187ba166dcc (blob d6eae1e268df6f24571c61546fe34fc62f509d20): The design separates evidence from the conclusion it supports.

Proposed protected behavior: Each bound reference includes owning scope, source revision, byte digest, capture context and current verification state; identical bytes in distinct claims remain distinct associations.

Revision 27 source observation at 2187ba166dcc (blob d6eae1e268df6f24571c61546fe34fc62f509d20): The pinned checksum checker validates returned rows rather than proving the complete required cut.
Proposed protected behavior: Require source scope, immutable source snapshot, actual bytes or independent scoped evidence reference, source and ingestion digests, and expected ordinal coverage. Validate against an independently attested cut before claiming completeness; use typed Unverified, Incomplete and Verified states.

Reconciliation rule: Preserve finding identity and supporting evidence record references as independent fields; a finding alone does not prove evidence completeness.

# Integration

```text
authorized evidence owner
   ↓
scoped audit or compliance component
   ↓
authorized reviewer
```

# Scalability

No semantic limit is imposed on eligible population or record counts. Apply explicit per-scope resource budgets.

# Determinism

Freeze evidence cut and procedure versions and sort by stable identity.

# Resource safety

Use Safe Rust with bounded native concurrency. Remove staged copies only in accordance with retention policy.

# Errors

Distinguish invalid, incomplete, refused, conflict and unknown.

# Serialization

Bind scoped identity, typed measure and unit where relevant, exact source cut, schema version and distinct owner-proven receipts.

Persist original evidence ID, source authority, capture time, scope, permitted use, retention state and redacted projection digest separately.

# Testing

File-specific proposed acceptance (NotRun): Given a mock finding F1 rather than its supporting evidence record, show F1 and missing evidence reference without asserting review completion.

Proposed acceptance IDs ASX03, ASX14 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs AU01, AU02, AU06, AU07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]