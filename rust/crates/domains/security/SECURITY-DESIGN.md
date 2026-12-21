Worked for 1m 32s

### Vimbai Security Crate — Repository-aligned design

### 1\. Repository discovery

I have accessed the actual Vimbai repository through the Mukandara Repository Manager and pinned the inspection to commit:

`f4e086f27f76e40a8ff77a2176b82a42422f342a`

An important correction to the previous design is already established: Vimbai has an existing security crate. We must not create another one.

Its actual location is:

```text
Vimbai/
└── rust/
    └── crates/
        └── domains/
            └── security/
                ├── Cargo.toml
                └── src/
                    ├── lib.rs
                    └── zero_trust.rs
```

The [Rust workspace manifest](https://github.com/Benwellonedge28/Vimbai/blob/f4e086f27f76e40a8ff77a2176b82a42422f342a/rust/Cargo.toml?utm_source=chatgpt.com) already registers this crate.

The repository also has separate crates for identity, RBAC, ABAC, tenancy, auditing, offline synchronisation and the ledger. These must retain their established responsibilities.

The existing [AGENTS.md](https://github.com/Benwellonedge28/Vimbai/blob/f4e086f27f76e40a8ff77a2176b82a42422f342a/AGENTS.md?utm_source=chatgpt.com) explicitly requires repository discovery, architectural consistency, privacy, offline-first operation, database neutrality, resource awareness and clearly defined ownership.

Consequently, this design must expand the existing security crate without absorbing or duplicating other authoritative crates.

### 2\. Existing security crate: verified implementation

The actual Cargo package name is:

```toml
[package]
name = "vimbai_service_security"
```

Its current dependencies are:

```toml
[dependencies]
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
serde_json = { workspace = true }
```

The existing `lib.rs` already enforces:

```rust
#![forbid(unsafe_code)]

pub mod zero_trust;
```

The [zero_trust.rs](https://github.com/Benwellonedge28/Vimbai/blob/f4e086f27f76e40a8ff77a2176b82a42422f342a/rust/crates/domains/security/src/zero_trust.rs?utm_source=chatgpt.com) module documents existing behaviour that includes:

| Existing capability  | Current behaviour described in source         |
| -------------------- | --------------------------------------------- |
| Access policies      | Caller-owned, Book-scoped records             |
| Access attempts      | Granted and refused decisions recorded        |
| Role requirements    | Any required role may satisfy the role gate   |
| Clearance levels     | Public, internal, confidential and restricted |
| MFA requirements     | Checked when required by policy               |
| Address restrictions | Applied when configured                       |
| Policy selection     | First matching policy selected                |
| Policy updates       | Existing policy replaced                      |
| Unknown clearance    | Interpreted as the lowest clearance           |

### 2.1 Security weaknesses requiring architectural resolution

The existing module explicitly preserves historical service behaviour. Several of those behaviours require review before it can become a stronger security foundation.

| Existing behaviour                                       | Proposed improvement                                                  |
| -------------------------------------------------------- | --------------------------------------------------------------------- |
| First matching policy wins                               | Deterministic evaluation of all applicable policies                   |
| Unknown clearance treated as public                      | Explicit validation and rejection of invalid security classifications |
| Fixed clearance vocabulary                               | Versioned, configurable classification policies                       |
| Whole-policy replacement                                 | Immutable policy revisions with atomic activation                     |
| Empty role requirements permit passage through that gate | Explicit policy semantics and independent mandatory authorisation     |
| Historical access decisions                              | Cryptographically verifiable, durable security evidence               |

These are proposed changes to documented compatibility behaviour. They must not be introduced silently; applicable architectural decisions, migration requirements and compatibility tests must govern the transition.

### 3\. Architectural boundaries

The repository's [dependency rules](https://github.com/Benwellonedge28/Vimbai/blob/f4e086f27f76e40a8ff77a2176b82a42422f342a/docs/architecture/dependency-rules.md?utm_source=chatgpt.com) distinguish common primitives, kernel, platform, domain, adapter and application crates.

The security crate is currently a domain crate, not the universal owner of every security primitive.

The previous proposal to move authentication, RBAC, ABAC and ledger integrity into this crate would therefore risk violating the established architecture.

### 3.1 Additional findings from the actual source

The implementation contains calls to:

```rust
Records::new(graph, POLICY).list(scope, 1000)?
```

The same fixed retrieval limit is used when reading access attempts.

This creates a potential correctness problem: an applicable security policy outside the retrieved records may never participate in evaluation.

The crate also accepts evaluation attributes such as `user_roles`, `user_clearance`, `mfa_verified` and `source_ip` from a JSON payload. These attributes must not be treated as authoritative authentication evidence without verification by the appropriate upstream component.

Whether this creates an exploitable application-level vulnerability depends on the API and runtime enforcement paths, which require further inspection.

These findings establish concrete requirements for strengthening the existing crate.

### 4\. Corrected security authority model

The repository already separates security-related responsibilities across several crates. The following architecture preserves those boundaries.

Logical security responsibilities, not a literal Cargo dependency graph.

### 4.1 Existing authoritative components

| Actual repository location          | Responsibility to preserve                                      |
| ----------------------------------- | --------------------------------------------------------------- |
| crates/domains/security             | Book security policies and access decision records              |
| crates/platform/identity            | Identity, credentials, authentication and sessions              |
| crates/platform/access-control/rbac | Roles, permissions, assignments and inheritance                 |
| crates/platform/access-control/abac | Attribute rules, evaluation and obligations                     |
| crates/platform/tenancy             | Organisation and tenant access                                  |
| crates/platform/offline-sync        | Synchronisation and conflict handling                           |
| crates/kernel/ledger-core           | Financial posting integrity, hash chain and reversal validation |
| crates/kernel/ledger-services       | Ledger reading and reconciliation                               |
| crates/domains/audit                | Audit-domain services                                           |
| crates/adapters/database            | Database-neutral persistence                                    |
| crates/common                       | Shared primitives and monetary representation                   |
| crates/application                  | Cross-domain orchestration                                      |

### 4.2 Mandatory dependency restrictions

The repository's existing R5 rule permits domain crates to depend on common, kernel, calculations, platform and adapter crates.

It prohibits direct domain-to-domain dependencies.

Therefore:

* The security crate MUST NOT directly import the audit domain.

* The ledger kernel MUST NOT depend on the security domain.

* Identity, RBAC and ABAC MUST NOT be reimplemented inside the security domain.

* Cross-domain workflows MUST use established published interfaces and application orchestration.

* Security integration MUST preserve the kernel's independent financial posting authority.

### 5\. Proposed expansion of the existing security crate

The following is a proposed target structure, not a claim that these files already exist.

```text
rust/crates/domains/security/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── zero_trust.rs
    ├── foundation/
    ├── context/
    ├── classification/
    ├── policies/
    ├── evaluation/
    ├── enforcement/
    ├── obligations/
    ├── approvals/
    ├── delegation/
    ├── transaction_security/
    ├── monetary_security/
    ├── concurrency_security/
    ├── ledger_security/
    ├── organisation_security/
    ├── book_security/
    ├── offline_security/
    ├── synchronisation_security/
    ├── cryptographic_policy/
    ├── key_policy/
    ├── data_protection/
    ├── access_evidence/
    ├── resource_security/
    ├── risk/
    ├── quarantine/
    ├── incident_response/
    ├── recovery/
    ├── compliance/
    ├── verification/
    ├── compatibility/
    └── diagnostics/
```

The existing `zero_trust.rs` shall remain the compatibility entry point during migration. There must not be two independent production policy engines.

### 6\. Foundation

```text
foundation/
├── mod.rs
├── identifiers.rs
├── types.rs
├── versions.rs
├── invariants.rs
├── errors.rs
├── results.rs
├── capabilities.rs
├── security_domains.rs
├── resource_budgets.rs
└── validation.rs
```

This module shall own security-domain-specific vocabulary.

Shared identifiers, money types, hashing primitives and other existing common definitions shall be imported from their authoritative components rather than copied.

### 7\. Security context

```text
context/
├── mod.rs
├── actor.rs
├── subject.rs
├── resource.rs
├── action.rs
├── organisation.rs
├── book.rs
├── authentication_evidence.rs
├── device_evidence.rs
├── network_evidence.rs
├── policy_snapshot.rs
├── transaction_context.rs
├── provenance.rs
├── builder.rs
└── validation.rs
```

### 7.1 Security context requirements

The context shall distinguish authenticated evidence from caller-supplied assertions.

| Attribute                | Authoritative source                 |
| ------------------------ | ------------------------------------ |
| Actor identity           | Identity platform                    |
| Role assignments         | RBAC platform                        |
| Authentication assurance | Identity platform                    |
| MFA status               | Verified authentication session      |
| Organisation membership  | Tenancy authority                    |
| Book access              | Established Book access rules        |
| Clearance                | Authorised classification assignment |
| Source address           | Trusted network boundary             |
| Requested operation      | Validated application request        |
| Policy version           | Active security policy snapshot      |

The security crate MUST NOT accept arbitrary client assertions as sufficient proof of identity, permissions or MFA completion.

### 8\. Security classification

```text
classification/
├── mod.rs
├── model.rs
├── registry.rs
├── hierarchy.rs
├── clearance.rs
├── assignments.rs
├── compartments.rs
├── dominance.rs
├── validation.rs
├── migration.rs
└── evidence.rs
```

The existing four clearance levels shall be preserved as a compatibility vocabulary until an authorised migration is completed.

Future classification policies shall support configurable hierarchies, compartments and organisation-specific classifications.

Unknown classifications shall not silently become public classifications in authoritative enforcement.

### 9\. Policy management

```text
policies/
├── mod.rs
├── model.rs
├── identifiers.rs
├── scope.rs
├── registry.rs
├── validation.rs
├── repositories.rs
├── queries.rs
├── lifecycle/
│   ├── mod.rs
│   ├── creation.rs
│   ├── revision.rs
│   ├── approval.rs
│   ├── activation.rs
│   ├── suspension.rs
│   ├── retirement.rs
│   └── rollback.rs
├── versioning/
│   ├── mod.rs
│   ├── revision.rs
│   ├── snapshot.rs
│   ├── epoch.rs
│   └── compatibility.rs
├── inheritance/
│   ├── mod.rs
│   ├── organisation.rs
│   ├── book.rs
│   ├── resource.rs
│   ├── restrictions.rs
│   └── conflicts.rs
└── simulation/
    ├── mod.rs
    ├── scenarios.rs
    ├── impact.rs
    ├── comparison.rs
    └── reports.rs
```

### 9.1 Policy lifecycle

An activated policy revision shall be immutable.

Changes shall create new revisions rather than destroy the historical policy used to make previous decisions.

Policy activation shall be atomic and protected against concurrent modification.

### 10\. Policy evaluation

```text
evaluation/
├── mod.rs
├── request.rs
├── decision.rs
├── engine.rs
├── applicable_policies.rs
├── combining.rs
├── default_deny.rs
├── indeterminate.rs
├── explanation.rs
├── obligations.rs
├── determinism.rs
├── adapters/
│   ├── mod.rs
│   ├── identity.rs
│   ├── rbac.rs
│   ├── abac.rs
│   └── tenancy.rs
└── conditions/
    ├── mod.rs
    ├── classification.rs
    ├── authentication_assurance.rs
    ├── network_restrictions.rs
    ├── device_assurance.rs
    ├── temporal.rs
    └── resource_scope.rs
```

This module shall compose authoritative decisions from existing platform components.

It MUST NOT create another RBAC or ABAC implementation.

### 10.1 Decision semantics

| Decision          | Meaning                                                  |
| ----------------- | -------------------------------------------------------- |
| Permit            | Applicable requirements satisfied                        |
| Deny              | Operation prohibited                                     |
| Approval required | Operation cannot proceed until obligations are satisfied |
| Step-up required  | Additional authentication required                       |
| Indeterminate     | Insufficient or invalid security evidence                |
| Not applicable    | A particular policy does not govern the operation        |

An indeterminate result shall not grant access.

Explicit denial shall override conflicting grants under the proposed strengthened policy model, subject to compatibility approval.

### 11\. Enforcement contracts

```text
enforcement/
├── mod.rs
├── contract.rs
├── decision_binding.rs
├── preconditions.rs
├── obligations.rs
├── freshness.rs
├── revocation.rs
├── resource_binding.rs
├── operation_binding.rs
├── field_disclosure.rs
├── record_disclosure.rs
└── integration/
    ├── mod.rs
    ├── application.rs
    ├── api.rs
    ├── local_runtime.rs
    ├── storage.rs
    └── ledger.rs
```

The security domain shall define enforcement contracts. The application and relevant execution components shall enforce them at their actual operation boundaries.

A security decision shall not become an indefinitely reusable permission.

### 12\. Obligations

```text
obligations/
├── mod.rs
├── model.rs
├── registry.rs
├── validation.rs
├── satisfaction.rs
├── expiration.rs
├── authentication.rs
├── approval.rs
├── disclosure.rs
├── audit.rs
└── verification.rs
```

Existing ABAC obligations shall be consumed through their established interfaces.

The security domain shall coordinate additional security-policy requirements without replacing the ABAC engine.

### 13\. Approval security

```text
approvals/
├── mod.rs
├── requirements.rs
├── transaction_binding.rs
├── policy_binding.rs
├── maker_checker.rs
├── separation_of_duties.rs
├── distinct_approvers.rs
├── quorum_policy.rs
├── expiration.rs
├── invalidation.rs
├── evidence.rs
└── verification.rs
```

Approval security shall ensure that approval applies to the exact operation being executed.

The existing workflow domain shall retain workflow ownership. Security approval requirements and workflow execution shall be composed through the application layer.

### 14\. Delegated authority

```text
delegation/
├── mod.rs
├── model.rs
├── grants.rs
├── scope.rs
├── attenuation.rs
├── constraints.rs
├── expiration.rs
├── revocation.rs
├── chains.rs
└── verification.rs
```

Delegation shall never grant authority greater than the delegating principal possesses.

### 15\. Financial transaction security

```text
transaction_security/
├── mod.rs
├── envelope.rs
├── context_binding.rs
├── canonical_payload.rs
├── provenance.rs
├── validation.rs
├── authorisation.rs
├── signing/
│   ├── mod.rs
│   ├── requirements.rs
│   ├── payload_binding.rs
│   ├── provider_contract.rs
│   └── verification.rs
├── replay/
│   ├── mod.rs
│   ├── request_binding.rs
│   ├── nonce_policy.rs
│   ├── sequence_policy.rs
│   ├── idempotency_contract.rs
│   └── duplicate_detection.rs
├── commit/
│   ├── mod.rs
│   ├── preconditions.rs
│   ├── decision_freshness.rs
│   ├── policy_epoch.rs
│   ├── revocation_epoch.rs
│   ├── fencing_contract.rs
│   └── evidence_contract.rs
└── receipts/
    ├── mod.rs
    ├── model.rs
    ├── transaction_binding.rs
    ├── signature_requirements.rs
    └── verification.rs
```

### 15.1 Authoritative transaction lifecycle

* Authenticate the principal using the existing identity platform.

* Resolve organisation and Book authority.

* Construct a trusted security context.

* Evaluate applicable RBAC, ABAC and Book security policies.

* Verify transaction integrity and required approvals.

* Validate replay and idempotency conditions.

* Submit the financial operation to the existing ledger authority.

* Revalidate security preconditions at the authoritative commit boundary.

* Commit financial effects and required durable security evidence.

* Return the transaction receipt.

The exact transaction boundary must be established through the existing application, ledger and database adapter implementations.

The security domain shall not implement its own financial posting engine.

### 16\. Monetary security

The repository's existing [MONEY.md](https://github.com/Benwellonedge28/Vimbai/blob/f4e086f27f76e40a8ff77a2176b82a42422f342a/rust/MONEY.md?utm_source=chatgpt.com) identifies `vimbai_common::Money` as the authoritative monetary representation.

It also documents arbitrary-precision monetary storage and a six-decimal wire formatting boundary.

Therefore, a second monetary type must not be introduced.

```text
monetary_security/
├── mod.rs
├── contract.rs
├── validation.rs
├── currency_binding.rs
├── amount_constraints.rs
├── precision/
│   ├── mod.rs
│   ├── input_validation.rs
│   ├── scale_validation.rs
│   ├── precision_loss.rs
│   └── canonicalisation.rs
├── rounding/
│   ├── mod.rs
│   ├── policy_binding.rs
│   ├── evidence.rs
│   └── validation.rs
└── resources/
    ├── mod.rs
    ├── input_budget.rs
    ├── computational_budget.rs
    ├── memory_budget.rs
    └── exhaustion.rs
```

The security domain shall protect the money engine against malformed input, resource exhaustion, unauthorised rounding and currency substitution.

Arithmetic semantics remain with `vimbai_common::Money` and the appropriate financial components.

The existing six-decimal wire boundary requires separate verification against the exact-amount requirements discussed earlier.

### 17\. Concurrency security

```text
concurrency_security/
├── mod.rs
├── contract.rs
├── decision_epoch.rs
├── policy_epoch.rs
├── revocation_epoch.rs
├── stale_decision.rs
├── commit_preconditions.rs
├── toctou.rs
├── fencing.rs
├── concurrent_approval.rs
├── concurrent_revocation.rs
├── concurrent_policy_change.rs
├── duplicate_commit.rs
├── conflict_evidence.rs
└── verification.rs
```

### 17.1 Concurrent revocation example

Proposed commit-time security semantics for a connected authoritative ledger.

Security epochs and fencing tokens must participate in the appropriate consistency mechanism. Merely checking a version before starting a database transaction does not eliminate the race condition.

### 18\. Ledger security contracts

```text
ledger_security/
├── mod.rs
├── contract.rs
├── posting_requirements.rs
├── journal_access.rs
├── account_access.rs
├── period_access.rs
├── reversal_requirements.rs
├── adjustment_requirements.rs
├── reconciliation_access.rs
├── historical_access.rs
├── projection_disclosure.rs
├── evidence_binding.rs
└── verification.rs
```

The existing ledger kernel contains:

```text
kernel/ledger-core/src/
├── analytics.rs
├── double_entry.rs
├── hash_chain.rs
├── lib.rs
└── reversal.rs
```

The repository explicitly reserves `validate_lines`, `validate_money_lines`, `compute_entry_hash` and `check_reversal` definitions to the ledger kernel.

The security crate MUST NOT redefine these functions.

### 19\. Organisation and Book security

```text
organisation_security/
├── mod.rs
├── policy_scope.rs
├── security_domain.rs
├── membership_evidence.rs
├── privileged_access.rs
├── external_access.rs
├── key_scope.rs
├── isolation_requirements.rs
├── suspension.rs
└── recovery_requirements.rs

book_security/
├── mod.rs
├── policy_scope.rs
├── ownership_evidence.rs
├── access_requirements.rs
├── inheritance.rs
├── sharing_requirements.rs
├── reporting_disclosure.rs
├── export_requirements.rs
├── backup_requirements.rs
├── lifecycle_requirements.rs
└── isolation_verification.rs
```

The existing tenancy crate contains:

```text
platform/tenancy/src/
├── access.rs
├── organisation.rs
└── lib.rs
```

Organisation lifecycle and membership shall remain with their established authority.

The security domain shall enforce security policy requirements without independently changing Book ownership or organisation membership.

### 20\. Offline security

```text
offline_security/
├── mod.rs
├── authority_model.rs
├── local_security_context.rs
├── delegated_authority.rs
├── permissions/
│   ├── mod.rs
│   ├── lease.rs
│   ├── scope.rs
│   ├── expiration.rs
│   ├── restrictions.rs
│   └── verification.rs
├── transactions/
│   ├── mod.rs
│   ├── signature_requirements.rs
│   ├── sequence_requirements.rs
│   ├── provisional_evidence.rs
│   └── commit_requirements.rs
├── time/
│   ├── mod.rs
│   ├── trusted_time_contract.rs
│   ├── clock_rollback.rs
│   └── uncertainty.rs
└── reconciliation/
    ├── mod.rs
    ├── permission_revalidation.rs
    ├── revocation.rs
    ├── conflict_evidence.rs
    └── quarantine_requirements.rs
```

Vimbai shall distinguish between an independently authoritative offline Book and a disconnected replica of a shared Book.

A standalone local Book shall not require a connection to Vimbai's central infrastructure merely to record authorised transactions.

Shared Books shall apply explicit offline delegation and reconciliation policies.

### 21\. Synchronisation security

```text
synchronisation_security/
├── mod.rs
├── peer_requirements.rs
├── authentication_contract.rs
├── payload_binding.rs
├── signature_requirements.rs
├── replay_requirements.rs
├── checkpoint_requirements.rs
├── rollback_detection.rs
├── downgrade_protection.rs
├── conflict_evidence.rs
├── revoked_peer.rs
└── quarantine_requirements.rs
```

The existing `platform/offline-sync` crate contains `conflict.rs` and `sync.rs`.

It shall retain synchronisation and conflict-resolution authority. Security requirements must be integrated into that implementation through appropriate interfaces.

### 22\. Cryptographic security policy

```text
cryptographic_policy/
├── mod.rs
├── algorithm_policy.rs
├── provider_requirements.rs
├── assurance_levels.rs
├── algorithm_versions.rs
├── domain_separation.rs
├── encryption_requirements.rs
├── signature_requirements.rs
├── hashing_requirements.rs
├── randomness_requirements.rs
├── key_derivation_requirements.rs
├── downgrade_protection.rs
├── migration.rs
└── post_quantum/
    ├── mod.rs
    ├── key_establishment_policy.rs
    ├── signature_policy.rs
    ├── hybrid_policy.rs
    └── compatibility.rs
```

### 22.1 Cryptographic capability requirements

| Capability                     | Proposed baseline                         |
| ------------------------------ | ----------------------------------------- |
| Authenticated encryption       | AES-256-GCM or XChaCha20-Poly1305         |
| Password hashing               | Argon2id                                  |
| Signatures                     | Ed25519 or approved alternatives          |
| Key derivation                 | HKDF                                      |
| Hashing                        | Approved SHA-2, SHA-3 or BLAKE3 providers |
| Transport                      | TLS 1.3                                   |
| Post-quantum key establishment | ML-KEM                                    |
| Post-quantum signatures        | ML-DSA or SLH-DSA                         |
| Hardware protection            | Platform keystores, TPM or HSM            |

The existing identity platform already contains `crypto.rs`, `jose.rs`, `password.rs`, `totp.rs` and related authentication modules.

Their actual cryptographic implementations require further inspection before selecting new dependencies or assigning primitive ownership.

The security domain shall own applicable security policies, not duplicate cryptographic primitives.

### 23\. Key security policy

```text
key_policy/
├── mod.rs
├── security_domains.rs
├── organisation_keys.rs
├── book_keys.rs
├── device_keys.rs
├── signing_keys.rs
├── storage_keys.rs
├── backup_keys.rs
├── provider_requirements.rs
├── lifecycle/
│   ├── mod.rs
│   ├── generation_requirements.rs
│   ├── rotation_requirements.rs
│   ├── revocation_requirements.rs
│   ├── archival_requirements.rs
│   └── destruction_requirements.rs
└── recovery/
    ├── mod.rs
    ├── authorisation.rs
    ├── threshold_policy.rs
    ├── custodian_policy.rs
    └── verification.rs
```

Organisation A

Independent key domain

Book keys

Storage keys

Signing keys

Backup keys

Organisation B

Independent key domain

Book keys

Storage keys

Signing keys

Backup keys

Target independent encryption domains. No universal customer-data decryption key.

Key custody and key generation shall be implemented by the appropriate reviewed providers.

No new key-management crate shall be created until existing ownership and provider capabilities have been fully established.

### 24\. End-to-end data protection

```text
data_protection/
├── mod.rs
├── trust_model.rs
├── classification_policy.rs
├── encryption_policy.rs
├── disclosure_policy.rs
├── minimisation.rs
├── redaction.rs
├── retention_policy.rs
├── residency_policy.rs
├── export_policy.rs
├── storage/
│   ├── mod.rs
│   ├── authenticated_records.rs
│   ├── context_binding.rs
│   ├── encryption_requirements.rs
│   └── rollback_requirements.rs
├── backup/
│   ├── mod.rs
│   ├── encryption_requirements.rs
│   ├── manifest_requirements.rs
│   ├── integrity_requirements.rs
│   └── restoration_requirements.rs
└── memory/
    ├── mod.rs
    ├── secret_exposure_policy.rs
    ├── zeroisation_requirements.rs
    └── diagnostic_redaction.rs
```

### 24.1 Supported trust models

| Model                    | Security boundary                                  |
| ------------------------ | -------------------------------------------------- |
| Local-only               | Authorised local device                            |
| Customer-controlled E2EE | Authorised endpoints holding customer keys         |
| Self-hosted              | Customer-controlled processing infrastructure      |
| Managed deployment       | Explicitly declared trusted processing environment |
| Confidential computing   | Attested execution boundary where supported        |

Vimbai must distinguish ordinary encryption in transit and at rest from genuine end-to-end encryption.

A server that decrypts financial information for processing is part of the trusted processing boundary.

### 25\. Security evidence

```text
access_evidence/
├── mod.rs
├── model.rs
├── identifiers.rs
├── actor.rs
├── subject.rs
├── decision.rs
├── policy_revision.rs
├── context_digest.rs
├── transaction_binding.rs
├── reason_codes.rs
├── persistence.rs
├── queries.rs
├── pagination.rs
├── retention.rs
├── redaction.rs
├── integrity/
│   ├── mod.rs
│   ├── canonical_record.rs
│   ├── digest_contract.rs
│   ├── signature_contract.rs
│   ├── checkpoint_contract.rs
│   └── verification.rs
└── export/
    ├── mod.rs
    ├── evidence_bundle.rs
    ├── disclosure.rs
    └── verification.rs
```

The existing `AccessAttempt` record shall be migrated or extended rather than replaced by an unrelated second access-history system.

Evidence shall identify the actual actor separately from the subject being evaluated.

Cryptographic ledger integrity remains with the ledger kernel. Security decision evidence may use approved integrity mechanisms without redefining ledger entry hashing.

### 26\. Resource security

```text
resource_security/
├── mod.rs
├── policy.rs
├── budgets.rs
├── admission_control.rs
├── input_validation.rs
├── memory_requirements.rs
├── computational_requirements.rs
├── cryptographic_cost.rs
├── decimal_cost.rs
├── policy_evaluation_cost.rs
├── relationship_traversal_cost.rs
├── pagination.rs
├── rate_requirements.rs
├── fairness.rs
└── exhaustion.rs
```

### 26.1 Removal of arbitrary retrieval limits

The current `Records::list(scope, 1000)` calls must be reviewed against the existing store pagination interfaces.

The strengthened design shall support complete, consistent policy evaluation using indexed queries or cursor-based traversal.

A configurable resource budget may stop evaluation, but incomplete evaluation must never silently produce an authoritative permit.

There shall be no arbitrary architectural limit on the number of policies, organisations, Books or access records.

### 27\. Risk and anomaly detection

```text
risk/
├── mod.rs
├── model.rs
├── indicators.rs
├── assessment.rs
├── policy_binding.rs
├── explainability.rs
├── identity_risk.rs
├── device_risk.rs
├── transaction_risk.rs
├── offline_risk.rs
├── privilege_anomalies.rs
├── access_anomalies.rs
└── evidence.rs
```

Risk assessments shall not silently alter financial records.

Any automated restriction must be authorised by an applicable security policy and produce appropriate evidence.

### 28\. Quarantine

```text
quarantine/
├── mod.rs
├── model.rs
├── policy.rs
├── scope.rs
├── identities.rs
├── devices.rs
├── sessions.rs
├── books.rs
├── organisations.rs
├── transactions.rs
├── integrations.rs
├── release_requirements.rs
└── evidence.rs
```

Quarantine shall contain compromise within the smallest practical security boundary.

Organisation A

Operational

Organisation B

Quarantined

Organisation C

Operational

Target failure containment, subject to shared infrastructure limitations.

### 29\. Incident response

```text
incident_response/
├── mod.rs
├── incident.rs
├── classification.rs
├── severity.rs
├── triage.rs
├── escalation.rs
├── containment.rs
├── evidence_preservation.rs
├── notification_requirements.rs
├── remediation.rs
├── recovery_requirements.rs
└── playbooks/
    ├── mod.rs
    ├── credential_compromise.rs
    ├── key_compromise.rs
    ├── device_compromise.rs
    ├── tenant_breach.rs
    ├── malicious_sync.rs
    └── ransomware.rs
```

### 30\. Recovery and resilience

```text
recovery/
├── mod.rs
├── failure_model.rs
├── fail_secure.rs
├── degraded_operation.rs
├── recovery_policy.rs
├── authorisation.rs
├── identity_requirements.rs
├── device_requirements.rs
├── key_requirements.rs
├── policy_requirements.rs
├── backup_requirements.rs
├── ledger_requirements.rs
├── restoration_verification.rs
├── activation.rs
└── evidence.rs
```

| Failure scenario                      | Required behaviour                                       |
| ------------------------------------- | -------------------------------------------------------- |
| Policy evaluation failure             | Do not grant uncertain access                            |
| Key unavailable                       | Preserve protected data and initiate authorised recovery |
| Randomness failure                    | Reject operations requiring new randomness               |
| Security evidence persistence failure | Prevent unprotected authoritative commits                |
| Network partition                     | Apply declared offline authority                         |
| Compromised device                    | Revoke or quarantine within available connectivity       |
| Storage corruption                    | Isolate affected records and verify restoration          |
| Invalid policy activation             | Preserve the last verified policy                        |
| Organisation compromise               | Contain affected organisation where possible             |

### 31\. Compliance

```text
compliance/
├── mod.rs
├── controls.rs
├── requirements.rs
├── mappings.rs
├── evidence.rs
├── exceptions.rs
├── assessment.rs
└── frameworks/
    ├── mod.rs
    ├── iso_27001.rs
    ├── iso_27701.rs
    ├── iso_22301.rs
    ├── soc2.rs
    ├── owasp_asvs.rs
    ├── owasp_masvs.rs
    ├── nist_ssdf.rs
    └── jurisdictional.rs
```

These proposed modules shall represent security controls and their evidence requirements. They shall not duplicate existing compliance-domain business services or claim certification.

### 32\. Independent verification

```text
verification/
├── mod.rs
├── invariants.rs
├── policy_verification.rs
├── decision_verification.rs
├── transaction_verification.rs
├── isolation_verification.rs
├── offline_verification.rs
├── recovery_verification.rs
├── evidence_verification.rs
├── historical_verification.rs
└── reports.rs
```

### 33\. Compatibility and migration

```text
compatibility/
├── mod.rs
├── legacy_policy.rs
├── legacy_attempt.rs
├── legacy_evaluation.rs
├── response_shapes.rs
├── clearance_mapping.rs
├── policy_migration.rs
├── evidence_migration.rs
├── version_negotiation.rs
└── verification.rs
```

Existing compatibility behaviour is explicitly tested in `zero_trust.rs`.

The migration shall preserve supported response contracts while preventing legacy simulation behaviour from becoming an authoritative security bypass.

Changes to first-policy selection, clearance handling and policy replacement require explicit architectural approval.

### 34\. Diagnostics

```text
diagnostics/
├── mod.rs
├── codes.rs
├── severity.rs
├── context.rs
├── redaction.rs
├── remediation.rs
├── machine_readable.rs
└── reporting.rs
```

Diagnostics shall be deterministic, machine-readable and privacy-preserving.

They shall not expose credentials, private keys, confidential financial data or unnecessary details about protected resources.

### 35\. Mandatory security invariants

| Identifier | Invariant                                                            |
| ---------- | -------------------------------------------------------------------- |
| SEC-001    | No unauthenticated authoritative security context                    |
| SEC-002    | No implicit permission from client-supplied claims                   |
| SEC-003    | No unauthorised cross-organisation access                            |
| SEC-004    | No unauthorised cross-Book access                                    |
| SEC-005    | No duplicate authoritative security engine                           |
| SEC-006    | No silent permission grant on evaluation failure                     |
| SEC-007    | No incomplete policy evaluation producing permission                 |
| SEC-008    | No unauthorised policy activation                                    |
| SEC-009    | No silent destruction of historical policy evidence                  |
| SEC-010    | No approval reuse for altered transactions                           |
| SEC-011    | No unrestricted delegation                                           |
| SEC-012    | No stale permission accepted outside declared consistency rules      |
| SEC-013    | No duplicate financial effect through replay                         |
| SEC-014    | No unauthorised monetary precision manipulation                      |
| SEC-015    | No independent security-domain ledger implementation                 |
| SEC-016    | No silent cryptographic downgrade                                    |
| SEC-017    | No plaintext fallback when encryption fails                          |
| SEC-018    | No universal customer decryption key                                 |
| SEC-019    | No unaudited privileged financial operation                          |
| SEC-020    | No security bypass through recovery                                  |
| SEC-021    | No unverified backup activation                                      |
| SEC-022    | No unrestricted resource consumption                                 |
| SEC-023    | No arbitrary architectural capacity limits                           |
| SEC-024    | No unsupported claim of instant offline revocation                   |
| SEC-025    | No mandatory central-server dependency for independent offline Books |
| SEC-026    | No weakening of baseline security by subscription tier               |
| SEC-027    | No first-party unsafe Rust                                           |
| SEC-028    | No prohibited Cargo dependency                                       |
| SEC-029    | No competing ledger posting authority                                |
| SEC-030    | No unverified production-readiness declaration                       |

### 36\. Testing architecture

The repository already uses inline Rust tests, HTTP integration tests and workspace-level financial-integrity and scale suites.

The security crate should follow those mechanisms rather than create an unrelated testing framework.

### 36.1 Crate-level tests

Proposed test organisation:

```text
rust/crates/domains/security/tests/
├── security_contracts.rs
├── policy_lifecycle.rs
├── policy_evaluation.rs
├── compatibility.rs
├── classification.rs
├── security_context.rs
├── access_evidence.rs
├── pagination.rs
├── resource_exhaustion.rs
├── concurrent_policy_changes.rs
├── concurrent_revocation.rs
├── transaction_binding.rs
├── offline_authority.rs
├── isolation.rs
├── recovery.rs
└── support/
    ├── mod.rs
    ├── fixtures.rs
    ├── policies.rs
    ├── contexts.rs
    └── evidence.rs
```

### 36.2 Existing application integration points

The existing API-server test suite already includes:

```text
rust/apps/api-server/tests/
├── identity_http.rs
├── mfa_http.rs
├── mfa_auth_http.rs
├── idempotency_http.rs
├── ledger_http.rs
├── audit_http.rs
├── book_sync_http.rs
├── encrypted_backup_http.rs
└── accounting_end_to_end_http.rs
```

These tests shall be expanded where appropriate rather than duplicated.

### 36.3 Required adversarial scenarios

| Scenario                              | Expected result                                |
| ------------------------------------- | ---------------------------------------------- |
| Forged role claims                    | Rejected as authoritative evidence             |
| Forged MFA status                     | Rejected                                       |
| Forged source address                 | Cannot override trusted network evidence       |
| Unknown clearance                     | Explicit validation failure                    |
| Conflicting policies                  | Deterministic approved combining behaviour     |
| Policy beyond the first 1,000 records | Correctly evaluated                            |
| Concurrent permission revocation      | Stale authorisation cannot bypass commit rules |
| Modified approved transaction         | Approval invalidated                           |
| Replayed transaction                  | No duplicate financial effect                  |
| Cross-Book request                    | Denied                                         |
| Cross-organisation request            | Denied                                         |
| Malicious decimal input               | Safely rejected within resource budgets        |
| Corrupted security evidence           | Detected                                       |
| Compromised synchronisation peer      | Contained according to policy                  |
| Interrupted policy activation         | Previous consistent state preserved            |
| Invalid backup restoration            | Activation refused                             |

### 37\. Repository enforcement

The existing repository already provides a dependency boundary command:

```bash
cargo run -p xtask -- boundaries
```

The implementation shall continue using this mechanism.

Additional security gates should be integrated into the established `xtask` and workspace test infrastructure only after inspecting their current implementation.

Proposed gates include authority duplication detection, security-context provenance verification, forbidden production bypass detection, policy pagination correctness, cryptographic dependency review and mandatory security test registration.

### 38\. Implementation order

| Phase | Work                                                            |
| ----- | --------------------------------------------------------------- |
| 0     | Complete repository discovery and architectural reconciliation  |
| 1     | Preserve existing zero-trust compatibility tests                |
| 2     | Define security-domain foundation and trusted context           |
| 3     | Correct policy retrieval and resource-budget behaviour          |
| 4     | Define versioned policy lifecycle                               |
| 5     | Integrate existing RBAC, ABAC, identity and tenancy authorities |
| 6     | Implement approved policy combining semantics                   |
| 7     | Strengthen access decision evidence                             |
| 8     | Integrate transaction security contracts                        |
| 9     | Establish commit-time authorisation guarantees                  |
| 10    | Integrate monetary resource protection                          |
| 11    | Strengthen Book and organisation isolation                      |
| 12    | Integrate offline authority and synchronisation security        |
| 13    | Establish cryptographic and key policy contracts                |
| 14    | Integrate data protection and backup requirements               |
| 15    | Implement recovery, quarantine and incident requirements        |
| 16    | Complete adversarial and resilience verification                |
| 17    | Independent review and production qualification                 |

Each phase shall preserve the repository's dependency rules and existing authoritative interfaces.

### 39\. Design readiness and outstanding repository verification

Repository inspection status

Existing security crate identified

Security crate manifest and root module inspected

Existing zero-trust implementation substantially inspected

Workspace dependency rules inspected

Related platform and ledger directory structures identified

Complete AGENTS.md inspection

All applicable architectural decisions

Complete security call-chain inspection

All related crate source files

Branches, pull requests and work claims

Complete roadmap inspection

Per-file design contracts

Executable verification

### 40\. Final assessment

This design is substantially better aligned with the actual repository than the previous proposal because it identifies the existing `vimbai_service_security` crate, preserves the established platform and kernel authorities, and addresses specific weaknesses observed in the current zero-trust source.

However, I have not completed the entire repository audit. Several large files were returned in partial chunks, the complete architectural decision inventory remains unverified, and the API-to-ledger security enforcement path has not been fully traced.

The proposed new directories and files are architectural recommendations, not verified missing components. I have not established that every proposed responsibility belongs in this crate after inspecting every related implementation.

Accordingly, this document must remain a working design draft. It should not yet be frozen as an implementation-ready specification.



## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 077 implementation handoff reconciliation.** Read-only qualification is not a deployment grant; migration and rollback require distinct authorized scopes and digest-bound decisions. See [operation contracts](../../../../review/BATCH-077-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-077-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 076 implementation handoff reconciliation.** Qualify publication under current scope, distinguish revocation of managed access from a previously downloaded copy, and keep omitted data outside released bytes. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Bind action, entity, perimeter and cut independently; redact inaccessible facts without revealing existence on denied lookups. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Treat receipt text and metadata as inert inputs; local by default for this pilot, independent access/redaction and no outbound action. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Commercial revocation does not replace data-access enforcement; after principal revocation do not disclose from cached entitlements. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Protect employee identities at query, evidence, publication and export stages; a permit is not posting or payment. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** A permit never substitutes for certified owner state; reject mismatched custody, document or tenant context without opening a fallback path. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Evaluate project and restricted-fund policy independently from Workflow state, with no automatic grant escalation or budget increase. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 112 reconciliation.** Verify archival approval and exact bytes independently of current disclosure, protection and placement. See [depth review](../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md).


### Owner-review clarification: independent Security and effect evidence (Proposed; NotRun)

Security owns the protective-decision evidence boundary, not the independent origin of Identity, Access Control or Tenancy facts, not the legal or financial meaning of an operation, and not durable financial execution. Keep decision provenance, exact declared scope, policy edition, and separately supplied effect-result evidence independent. A decision label, a transport acknowledgement, an audit observation, a displayed balance or an observed receipt is not proof that a financial effect committed. A downstream reader may report the supplied evidence grade and known/unknown outcome, but this design does not define or authorize a protected effect, grant, external payment or new disclosure.

Preserve distinct denial, indeterminate assessment, unavailable or stale evidence, incomplete coverage and unknown external effect. A denied decision and an unknown effect are different claims about different owner records. Consent or classification references are documentary facts from their owning boundaries; neither imports a permission nor establishes a new lawful disclosure. An approved minimum metadata projection is distinct from underlying protected content; redacted or withheld fields must not become zero, false or inferred absence. Historical records remain immutable, and prior compatibility and published feature descriptions remain unchanged.

Proposed isolated acceptance (NotRun): two fictitious journal records share a reported Security decision label but only one independently supplies the original durable result reference. Preserve the decision and result evidence as different observations; do not report the second as posted. A second pair distinguishes an explicit denied assessment from an indeterminate assessment with missing source edition. A third pair distinguishes an omitted/redacted field from explicit zero. No actual access decision or financial effect is exercised. This addition is review material, not implementation evidence or a superseding policy.

<!-- Standard ten-section synopsis, owner-approved formatting only; not a superseding policy. -->

# Ownership

This file owns the Security crate-wide architectural design and documentary protective-decision evidence boundary described in the existing owner design, including provenance, declared scope and decision evidence. This standard-format synopsis is a navigation and review aid only; all preceding governing text and qualification gates are retained.

# Does not own

This file does not own Identity authentication facts, Tenancy or Book scope, access-grant state, Accounting meaning, durable Ledger effects, payment execution, actual access decisions or new protected disclosures. The existing authoritative owners retain those responsibilities.

# Invariants

Keep protective-decision evidence independent from separately supplied effect-result evidence. Explicit denial, indeterminate review, unavailable source evidence, incomplete coverage and unknown effect are distinct; a decision label or receipt display does not establish financial commitment. Historical scope, source editions and prior compatibility are preserved.

# Integration

```text
Independent Identity, Access Control, Tenancy and result-owner evidence
   ↓
Security architectural documentary boundary
   ↓
Scoped evidence readers and existing domain owners
```

# Scalability

No semantic limit is imposed on eligible scoped documentary evidence references or editions. Use configured read budgets with explicit completeness and continuation; not a new limit on live policy or operational execution.

# Determinism

For a fixed source edition, declared scope and independently reported result references, identical inputs produce identical documentary descriptions. Later revisions do not reinterpret historical evidence; no ambient clock or display label can turn missing evidence into an outcome.

# Resource safety

Use Safe Rust and bounded review-read resources for any subsequently accepted design; preserve classification and minimum necessary metadata. No credentials, unapproved protected content, actual authority changes or external effects are introduced by this synopsis.

# Errors

Keep denied review, indeterminate assessment, source unavailable or stale, incomplete evidence and unknown independent outcome distinguishable. None implies financial commitment or acceptance of a new governing policy.

# Serialization

Reference identities, original scope, policy edition, provenance, review disposition, independent effect-result reference and evidence completeness. Distinguish absence, explicit unknown, withheld/redacted fields and explicit zero. The established schema and owner decisions remain authoritative.

# Testing

Proposed isolated documentary acceptance (NotRun): two fictional journal observations have the same Security decision label but only one has a separately supplied original result reference; their result states must remain distinct. A denied review and indeterminate review must not collapse. No live access, financial effect or actual disclosure exercised; the original governing acceptance requirements remain held.
