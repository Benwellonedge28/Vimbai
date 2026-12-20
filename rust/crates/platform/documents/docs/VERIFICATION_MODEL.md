# Document verification model

**Proposed design; NotRun.** Required by [Documents master §58](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/documents/VIMBAI-DOCUMENTS-DESIGN.md#L2086-L2114). Preserve the existing document types and scoped paths. This model is not a statement that the pinned code verifies all listed conditions.

A verification request names current scope/purpose, exact document and immutable revision, the assertion being checked, trusted source and applicable policy/version. Bind assertions to specific evidence: content equality, issuer identity, approval, signature, trusted time and underlying financial facts are distinct checks. A successful file-integrity check proves only matching content under its admitted algorithm; it does not authorize disclosure, establish the issuer or certify a financial effect. Do not invent cryptographic formats or substitute unqualified providers.

| Observation | Result and response |
|---|---|
| Revision and custody match, independent required evidence is qualified | Record the exact supported claim and scope, evidence identities and verifier. |
| Legitimate newer revision or source provider changes | Preserve the original result as historical; require new proof for current-version claims. |
| Signature, source, scope or revision contradicts the expected input | Refuse the claimed verification. Keep redacted conflict detail for authorized review. |
| Proof too weak, unavailable, or outside allowed budget | Return an explicit incomplete/unsupported condition. No fabricated “valid,” no unchecked output or fallback. |
| Current release scope or permission is denied | Do not release bytes or protected metadata. A historical valid result cannot bypass current policy. |

Source linkage and verification do not mutate a document revision, a payment event or ledger history. Corrected evidence is a new attributable record. On ambiguous external delivery, resolve the original scoped operation at the owner rather than creating a second effect.

**Acceptance:** modify the revision under identical identifier, then supply its predecessor’s valid proof; verification of the current revision must refuse. In an independent fixture select an authorized source with matching bytes but missing payment evidence; verify bytes only, never confirm payment. Confirm historical records remain intact. Executed evidence is required on the actual admitted target.


## Redacted derivative verifies actual released metadata

### Ownership

This file owns exact source/derivative lineage and qualified release evidence.

### Does not own

This file does not own granting permissions, interpreting hidden fields or proving financial truth.

### Invariants

Bind derivative to immutable source edition and redaction policy. Check actual released bytes and auxiliary metadata, not just body. Current release approval specific to recipient and edition; later correction needs fresh authority.

### Integration

~~~text
Original and derivative with current release decision
   ↓
Redacted derivative verifies actual released metadata
   ↓
Authorized export and audit
~~~

### Scalability

Check all derivative parts with bounded work and explicit missing verification.

### Determinism

Pin source, derivative and review edition.

### Resource safety

Do not reveal denied titles or hidden counts.

### Errors

ReleaseUnverified, RestrictedMetadataPresent, RevisionChanged.

### Serialization

Source/derivative identity, redaction and scoped decision references.

### Testing

**Proposed; NotRun.** Redacted export omits hidden auxiliary fields; source correction does not authorize new derivative.
