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
