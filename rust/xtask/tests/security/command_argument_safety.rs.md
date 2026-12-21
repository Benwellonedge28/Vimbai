# Ownership

This file owns the proposed test-only contract for XTASK static command descriptor approval metadata fixture. Exact planned fixture module: `rust/xtask/tests/security/command_argument_safety.rs`. [Owner master](../../XTASK-DESIGN.md) line 3387; SHA-256 `7a2870f3b2e23f48c62a4a9b7b19aa5e76964db722a7abc84d8d3a853e428bea`. Review baseline f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with design overlays 136 and 138–143.

# Does not own

It does not own live authentication, authorization, entitlement decisions, cryptographic processing, credentials, attack generation, active configuration, sending requests, opening connections, changing state or running a test. Only mock evidence and owner-reported decision references are in scope. The independently authoritative component retains its actual decision.

# Invariants

Fixture record: `CommandDescriptorFixture{fixture_target_ref,argument_schema_ref,fake_argument_refs,governance_report_ref}`. All references are fake opaque identities or symbolic report labels. The case is specifically “argument descriptor absent reviewed schema inventory”; expected fixture disposition: expected unsupported argument classification; no command or payload. Distinguish a failed eligibility or evidence assertion from an observed real permission decision, and never infer a permitted operation from missing evidence.

# Integration

```text
isolated fake fixture records and declared owner contract
    ↓
rust/xtask/tests/security/command_argument_safety.rs proposed documentary test
    ↓
independent fixture assertion report
```

# Scalability

No semantic limit is imposed on the number of distinct fixture identities and declared cases. Scope, profile and input revision remain explicit across batches; resource limits on test observations do not alter the expected classification.

# Determinism

The same read-only fixture data and declared owner report revisions produce the same expected result: expected unsupported argument classification; no command or payload. No wall-clock value, real service state or network content is needed. Unknown evidence remains independently represented.

# Resource safety

Inert synthetic metadata only. No actual credential, URL, sensitive record, command, live target, bypass payload, file access, traffic or resource exhaustion is needed. Temporary test evidence, if implemented later, must remain within a fixture-owned scope and have separately attributable cleanup; no shared or production resources.

# Errors

A fixture with “argument descriptor absent reviewed schema inventory” must expose its specific discrepancy in the assertion report. Preserve invalid, stale, conflicting and absent evidence separately; it may not be reported as a successful protected operation. Test harness setup failure is distinct from the expected fixture outcome.

# Serialization

Propose a versioned test evidence envelope containing `CommandDescriptorFixture{fixture_target_ref,argument_schema_ref,fake_argument_refs,governance_report_ref}`, synthetic fixture revision, expected assertion tag, optional observed report and `NotRun` initial disposition. Preserve opaque fake identities and exact revision labels. Do not serialize actual credentials, content or attack inputs.

# Testing

- `APPS144-RUST-XTASK-TESTS-SECURITY-COMMAND-ARGUMENT-SAFETY-RS` — **NotRun (proposed isolated synthetic test)**: argument descriptor absent reviewed schema inventory; expected: expected unsupported argument classification; no command or payload.
- Round-trip the mock evidence envelope without losing fixture identity, source revision, explicit absence or expected-versus-observed distinction.

No live requests, test implementation or execution are included. Implementation, policy and actual security qualifications remain held pending responsible owner review and separate executed evidence.
