# Ownership

This file owns the proposed test-only contract for API document read scope report association fixture. Exact planned fixture module: `rust/apps/api-server/tests/security_adversarial/unauthorized_document_download.rs`. [Owner master](../../API-SERVER-DESIGN.md) line 5110; SHA-256 `488386de59b6ad14d2676fd4a9c505e25fdbfbb4c9fb48b86f4296c293fdc170`. Review baseline f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with design overlays 136 and 138–143.

# Does not own

It does not own live authentication, authorization, entitlement decisions, cryptographic processing, credentials, attack generation, active configuration, sending requests, opening connections, changing state or running a test. Only mock evidence and owner-reported decision references are in scope. The independently authoritative component retains its actual decision.

# Invariants

Fixture record: `ApiDocumentReadFixture{document_ref,document_revision,request_scope_ref,owner_disclosure_report_ref_or_absent}`. All references are fake opaque identities or symbolic report labels. The case is specifically “document selection scope differs owner disclosure scope report”; expected fixture disposition: expected download authority unverified. Distinguish a failed eligibility or evidence assertion from an observed real permission decision, and never infer a permitted operation from missing evidence.

# Integration

```text
isolated fake fixture records and declared owner contract
    ↓
rust/apps/api-server/tests/security_adversarial/unauthorized_document_download.rs proposed documentary test
    ↓
independent fixture assertion report
```

# Scalability

No semantic limit is imposed on the number of distinct fixture identities and declared cases. Scope, profile and input revision remain explicit across batches; resource limits on test observations do not alter the expected classification.

# Determinism

The same read-only fixture data and declared owner report revisions produce the same expected result: expected download authority unverified. No wall-clock value, real service state or network content is needed. Unknown evidence remains independently represented.

# Resource safety

Inert synthetic metadata only. No actual credential, URL, sensitive record, command, live target, bypass payload, file access, traffic or resource exhaustion is needed. Temporary test evidence, if implemented later, must remain within a fixture-owned scope and have separately attributable cleanup; no shared or production resources.

# Errors

A fixture with “document selection scope differs owner disclosure scope report” must expose its specific discrepancy in the assertion report. Preserve invalid, stale, conflicting and absent evidence separately; it may not be reported as a successful protected operation. Test harness setup failure is distinct from the expected fixture outcome.

# Serialization

Propose a versioned test evidence envelope containing `ApiDocumentReadFixture{document_ref,document_revision,request_scope_ref,owner_disclosure_report_ref_or_absent}`, synthetic fixture revision, expected assertion tag, optional observed report and `NotRun` initial disposition. Preserve opaque fake identities and exact revision labels. Do not serialize actual credentials, content or attack inputs.

# Testing

- `APPS144-RUST-APPS-API-SERVER-TESTS-SECURITY-ADVERSARIAL-UNAUTHORIZED-DOCUMENT-DOWNLOAD-RS` — **NotRun (proposed isolated synthetic test)**: document selection scope differs owner disclosure scope report; expected: expected download authority unverified.
- Round-trip the mock evidence envelope without losing fixture identity, source revision, explicit absence or expected-versus-observed distinction.

No live requests, test implementation or execution are included. Implementation, policy and actual security qualifications remain held pending responsible owner review and separate executed evidence.
