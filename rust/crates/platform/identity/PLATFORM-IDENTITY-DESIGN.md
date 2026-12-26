**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI PLATFORM IDENTITY

### Comprehensive architecture and implementation design

Target document: `rust/crates/platform/identity/IDENTITY-DESIGN.md`

Existing package: `vimbai_sso`

Target design readiness: D4

Architectural classification: Platform authentication and digital identity infrastructure.

This design shall expand Vimbai's existing platform identity crate rather than introduce a competing authentication engine.

It shall incorporate the identity architecture, security integration, access-control, economic identity separation, universal Books, encrypted Book portability, documents, offline-first operation, sovereignty and independent self-hosting requirements discussed throughout this conversation.

The fundamental responsibility of this crate is to establish who or what is operating Vimbai, how that identity was authenticated, and what authoritative authentication evidence can be supplied to other components.

It shall not duplicate `domains/identity/`, `domains/security/`, access-control, tenancy, documents, ledger-core or any other authoritative component.

### PART I — VERIFIED REPOSITORY BASELINE

### 1\. Repository inspection

I have inspected the actual repository through the Repository Manager at commit:

`c987c8de13695cd953bf0f41c210cad7cd2fbc35`

[View the inspected platform identity crate](https://github.com/Benwellonedge28/Vimbai/tree/c987c8de13695cd953bf0f41c210cad7cd2fbc35/rust/crates/platform/identity)

The existing crate already contains substantially more than enterprise single sign-on. It includes account registration, password authentication, MFA, TOTP, recovery codes, sessions, identity providers and cryptographic token verification.

However, the repository contains an especially important inconsistency: the existing MFA module explicitly preserves legacy behaviour that accepts any six-digit code, while a separate TOTP module implements actual time-based one-time password verification.

The expanded design must reconcile these authentication paths before production use.

### 2\. Existing directory structure

```text
rust/crates/platform/identity/
├── Cargo.toml
└── src/
    ├── accounts.rs
    ├── claims.rs
    ├── clock.rs
    ├── crypto.rs
    ├── discovery.rs
    ├── error.rs
    ├── fixtures.rs
    ├── i18n.rs
    ├── idp.rs
    ├── jose.rs
    ├── lib.rs
    ├── mfa.rs
    ├── password.rs
    ├── provider.rs
    ├── recovery.rs
    ├── saml.rs
    ├── session.rs
    ├── store.rs
    ├── tests.rs
    └── totp.rs
```

### 3\. Existing package

```toml
[package]
name = "vimbai_sso"
version = "0.2.0"
edition = "2021"
description = "Enterprise SSO for Vimbai: OIDC and SAML verification, hardened sessions, internationalised. Safe Rust only."
license = "Proprietary"
```

The existing dependencies include:

```text
vimbai_common
vimbai_store
base64
chrono
hmac
indexmap
p256
quick-xml
rsa
serde
serde_json
sha2
sha1
getrandom
subtle
bcrypt
unicode-normalization
```

The package name shall remain `vimbai_sso` unless a separately approved migration justifies changing it.

Its description should eventually reflect its broader authentication responsibilities.

### 4\. Existing source-file assessment

| Existing file | Verified responsibility                                          | Required direction                              |
| ------------- | ---------------------------------------------------------------- | ----------------------------------------------- |
| accounts.rs   | User accounts, authentication, tokens and role-related behaviour | Expand authentication; reconcile role ownership |
| claims.rs     | Verified identity-provider claims                                | Expand typed claims and validation              |
| clock.rs      | Caller-supplied time and ISO rendering                           | Reconcile shared time primitives                |
| crypto.rs     | SHA-256 binding and Base64URL                                    | Reuse approved cryptographic primitives         |
| discovery.rs  | OIDC discovery                                                   | Strengthen trusted discovery                    |
| error.rs      | Stable authentication errors                                     | Expand without exposing secrets                 |
| fixtures.rs   | Test fixtures                                                    | Preserve and expand                             |
| i18n.rs       | Localised messages                                               | Reconcile common localisation                   |
| idp.rs        | Organisation-scoped provider registry                            | Expand configurable provider support            |
| jose.rs       | JWT/JWK/JWKS verification                                        | Strengthen protocol conformance                 |
| lib.rs        | Public crate interfaces                                          | Preserve compatibility                          |
| mfa.rs        | MFA enrolment and challenges                                     | Correct insecure legacy verification            |
| password.rs   | Password validation and hashing                                  | Versioned password migration                    |
| provider.rs   | Legacy provider enumeration                                      | Consolidate with idp.rs                         |
| recovery.rs   | Single-use recovery codes                                        | Expand secure recovery                          |
| saml.rs       | SAML assertion verification                                      | Complete supported XML signature profiles       |
| session.rs    | Session lifecycle and expiry                                     | Unify session authority                         |
| store.rs      | SSO authentication orchestration                                 | Reconcile with account authentication           |
| tests.rs      | Existing verification tests                                      | Expand production acceptance coverage           |
| totp.rs       | RFC 6238 TOTP implementation                                     | Reuse as authoritative TOTP mechanism           |

### 5\. Critical repository findings

| Finding | Required correction | Priority | |---|---|---| | Legacy MFA accepts arbitrary six-digit codes | Remove this behaviour from every production authentication path | Critical | | Authentication claims carry role permissions resolved at issuance | Prevent stale claims from bypassing current access-control and security decisions | Critical | | `accounts.rs` defines roles and 22 capabilities | Reconcile with RBAC and the authoritative resource/action catalogue | High | | MFA and account authentication contain overlapping responsibilities | Establish one authentication and MFA lifecycle | High | | `provider.rs` lists four providers while `idp.rs` lists five | Consolidate provider definitions | | `provider.rs` is not declared by the previously inspected library entry point | Determine whether it is obsolete before removal | | SAML enveloped-signature canonicalisation is not implemented | Support only verified profiles until complete | | ES384, ES512 and EdDSA are explicitly unsupported | Preserve explicit rejection until properly implemented | | Existing passwords use bcrypt | Preserve legacy verification and support controlled algorithm migration | | MFA enrolment replaces existing secrets and codes | Require verified, authorised replacement and recovery semantics | | Separate account and SSO session responsibilities | Reconcile into one authoritative session model |

These findings are based on inspected source and documented behaviour. The reachability of every legacy authentication path still requires gateway and runtime inspection.

### PART II — PURPOSE AND OWNERSHIP

### 6\. Platform identity mission

Platform identity shall establish and maintain authentication identities for:

* Human users.

* Devices.

* Services.

* Applications.

* API clients.

* Workers.

* Automated processes.

* Integration clients.

* Synchronisation nodes.

* Workloads.

* Intelligence components and authorised AI agents.

It shall support local, offline, cloud-hosted, self-hosted, enterprise and federated deployments without requiring every installation to depend on a central Vimbai identity authority.

### 7\. Separation of Vimbai's two identity crates

Platform identity

Who is operating Vimbai?

Accounts, credentials, authentication, sessions, tokens, MFA and authentication evidence.

Domain identity

Who is participating economically?

Legal identities, financial profiles, KYC, KYB, identity evidence and economic assurance.

Authorised subject association

Optional, evidence-supported and independently governed.

A platform account does not establish citizenship, legal ownership, financial identity or regulatory compliance.

Similarly, a verified economic identity does not automatically grant access to Vimbai.

### 8\. Authoritative responsibility matrix

| Capability                          | Authoritative owner            |
| ----------------------------------- | ------------------------------ |
| Authentication accounts             | Platform identity              |
| Authentication credentials          | Platform identity              |
| Password verification               | Platform identity              |
| Passkeys and authentication factors | Platform identity              |
| Authentication sessions             | Platform identity              |
| Authentication tokens               | Platform identity              |
| SSO and authentication federation   | Platform identity              |
| Authentication evidence             | Platform identity              |
| Account recovery execution          | Platform identity              |
| Legal and economic identity         | Domain identity                |
| KYC and KYB                         | Domain identity and compliance |
| Security assurance requirements     | Security                       |
| MFA and step-up requirements        | Security                       |
| General protective policies         | Security                       |
| Cryptographic and key policies      | Security                       |
| Role definitions and assignments    | RBAC                           |
| Attribute-based authorisation       | ABAC                           |
| Organisational membership           | Tenancy                        |
| Book lifecycle                      | Proposed Books infrastructure  |
| Document content and lifecycle      | Documents                      |
| OCR and multimodal extraction       | Multimodal                     |
| Financial postings                  | Ledger-core                    |
| Ledger service operations           | Ledger-services                |
| Financial recognition and reporting | Accounting and reporting       |
| Database isolation and durability   | Database adapters              |
| Synchronisation transport           | Offline-sync                   |
| Event publication                   | Platform events                |
| Cross-component orchestration       | Application                    |

### 9\. Fundamental guarantees

Platform identity shall provide:

| Guarantee         | Required behaviour                                                          |
| ----------------- | --------------------------------------------------------------------------- |
| Authenticity      | Credentials establish only the identity they validly prove                  |
| Integrity         | Authentication evidence cannot be silently altered                          |
| Confidentiality   | Credentials and secrets remain protected                                    |
| Isolation         | Authentication authorities and tenants remain appropriately separated       |
| Atomicity         | Credential replacement and one-time challenge consumption remain consistent |
| Durability        | Accepted authentication state changes survive supported failures            |
| Replay resistance | Single-use authentication evidence cannot be reused improperly              |
| Revocability      | Credentials and sessions can be invalidated                                 |
| Traceability      | Authentication outcomes retain appropriate evidence                         |
| Determinism       | Verification is reproducible for identical trusted inputs                   |
| Recoverability    | Interrupted authentication operations reconcile safely                      |
| Extensibility     | New authentication methods require no engine rewrite                        |
| Sovereignty       | Independent deployments can operate their own identity authorities          |
| Privacy           | Authentication collects only necessary information                          |

### PART III — EXPANDED CRATE STRUCTURE

### 10\. Complete target root structure

```text
rust/crates/platform/identity/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── IDENTITY-DESIGN.md
├── IDENTITY-CONTRACT.md
├── CHANGELOG.md
│
├── src/
│   ├── lib.rs
│   ├── accounts.rs
│   ├── claims.rs
│   ├── clock.rs
│   ├── crypto.rs
│   ├── discovery.rs
│   ├── error.rs
│   ├── fixtures.rs
│   ├── i18n.rs
│   ├── idp.rs
│   ├── jose.rs
│   ├── mfa.rs
│   ├── password.rs
│   ├── provider.rs
│   ├── recovery.rs
│   ├── saml.rs
│   ├── session.rs
│   ├── store.rs
│   ├── tests.rs
│   ├── totp.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── subjects/
│   ├── accounts/
│   ├── credentials/
│   ├── authentication/
│   ├── passwords/
│   ├── passwordless/
│   ├── passkeys/
│   ├── multifactor/
│   ├── challenges/
│   ├── sessions/
│   ├── tokens/
│   ├── claims/
│   ├── providers/
│   ├── protocols/
│   ├── federation/
│   ├── service_identity/
│   ├── device_identity/
│   ├── workload_identity/
│   ├── automation_identity/
│   ├── account_linking/
│   ├── account_lifecycle/
│   ├── recovery/
│   ├── offline_authentication/
│   ├── local_authentication/
│   ├── authentication_evidence/
│   ├── privacy/
│   ├── configuration/
│   ├── persistence/
│   ├── integration/
│   ├── events/
│   ├── migration/
│   ├── compatibility/
│   └── diagnostics/
│
├── contracts/
├── catalog/
├── specifications/
├── docs/
├── tests/
├── benches/
├── fixtures/
└── examples/
```

### Rust module ownership rule

Where an existing file and an expanded directory share a name, such as:

```text
src/accounts.rs
src/accounts/
```

The existing `accounts.rs` shall remain the module root and declare its nested modules.

A competing `accounts/mod.rs` shall not be created.

The same rule applies to `claims.rs`, `recovery.rs` and any other existing module root.

All newly proposed paths below are target architecture, not claims of existing implementation.

### 11\. Foundation

```text
src/foundation/
├── mod.rs
├── principal_id.rs
├── account_id.rs
├── credential_id.rs
├── session_id.rs
├── challenge_id.rs
├── provider_id.rs
├── issuer_reference.rs
├── identity_namespace.rs
├── authentication_context.rs
├── authentication_method.rs
├── authentication_status.rs
├── validity.rs
├── revision.rs
├── invariants.rs
└── validation.rs
```

The foundation shall define authentication-specific types.

General identifiers, clocks, hashing, serialization and cryptographic primitives must be reused where already provided by authoritative components.

### 12\. Contracts

```text
src/contracts/
├── mod.rs
├── authentication_contract.rs
├── account_contract.rs
├── credential_contract.rs
├── session_contract.rs
├── token_contract.rs
├── provider_contract.rs
├── challenge_contract.rs
├── recovery_contract.rs
├── evidence_contract.rs
├── persistence_contract.rs
├── security_requirements.rs
├── authorisation_binding.rs
├── time_provider.rs
├── randomness_provider.rs
├── event_contract.rs
└── compatibility_contract.rs
```

Contracts shall distinguish trusted infrastructure inputs from untrusted client inputs.

A client must not establish its own authentication assurance, MFA completion, trusted time, device trust or effective permissions merely by supplying those values in a request.

### PART IV — AUTHENTICATION PRINCIPALS AND ACCOUNTS

### 13\. Authentication subjects

```text
src/subjects/
├── mod.rs
├── principal.rs
├── principal_type.rs
├── principal_reference.rs
├── principal_registry.rs
├── principal_status.rs
├── principal_namespace.rs
├── principal_binding.rs
│
├── human/
│   ├── mod.rs
│   ├── human_principal.rs
│   └── account_reference.rs
│
├── non_human/
│   ├── mod.rs
│   ├── service_principal.rs
│   ├── device_principal.rs
│   ├── workload_principal.rs
│   └── automation_principal.rs
│
└── external/
    ├── mod.rs
    ├── external_principal.rs
    ├── issuer_subject.rs
    └── external_reference.rs
```

Authentication principals shall represent entities capable of proving their identity to Vimbai.

They shall not become a duplicate registry of economic participants.

### 14\. Accounts

```text
src/accounts.rs

src/accounts/
├── account.rs
├── account_profile.rs
├── account_registry.rs
├── account_status.rs
├── account_revision.rs
├── account_reference.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── registration_validation.rs
│   ├── local_registration.rs
│   ├── invitation_binding.rs
│   ├── external_registration.rs
│   └── registration_result.rs
│
├── identifiers/
│   ├── mod.rs
│   ├── username.rs
│   ├── email_identifier.rs
│   ├── telephone_identifier.rs
│   ├── normalization.rs
│   ├── uniqueness.rs
│   └── identifier_change.rs
│
├── management/
│   ├── mod.rs
│   ├── account_creation.rs
│   ├── account_update.rs
│   ├── account_preferences.rs
│   ├── account_suspension.rs
│   └── account_retirement.rs
│
└── queries/
    ├── mod.rs
    ├── account_lookup.rs
    ├── identifier_lookup.rs
    └── account_projection.rs
```

The existing username-or-email authentication behaviour shall be preserved where appropriate.

Account enumeration protections must cover registration, authentication, recovery and identifier changes.

Account contact verification establishes control of a communication channel, not necessarily legal identity.

### 15\. Account lifecycle

```text
src/account_lifecycle/
├── mod.rs
├── lifecycle_state.rs
├── transition.rs
├── transition_validation.rs
├── activation.rs
├── suspension.rs
├── restriction.rs
├── reactivation.rs
├── retirement.rs
├── deletion_request.rs
├── retention_binding.rs
└── historical_reference.rs
```

Registration initiated

Account established

Activation requirements satisfied

Active account

Restricted or suspended when required

Reactivated or retired

Lifecycle transitions require applicable authorisation and security conditions.

Deleting an authentication account must not automatically delete financial records, economic identity evidence, Book history or required audit references.

### PART V — CREDENTIALS AND AUTHENTICATION

### 16\. Credential architecture

```text
src/credentials/
├── mod.rs
├── credential.rs
├── credential_type.rs
├── credential_registry.rs
├── credential_reference.rs
├── credential_status.rs
├── credential_binding.rs
├── credential_revision.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── registration_challenge.rs
│   ├── registration_verification.rs
│   └── registration_result.rs
│
├── verification/
│   ├── mod.rs
│   ├── verification_request.rs
│   ├── verification_result.rs
│   ├── credential_validity.rs
│   └── proof_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── replacement.rs
    ├── rotation.rs
    ├── suspension.rs
    ├── revocation.rs
    └── retirement.rs
```

The credential registry shall support multiple independently managed credentials per principal.

Credential secrets shall never be exposed through general account queries, diagnostics, exports or events.

### 17\. Authentication engine

```text
src/authentication/
├── mod.rs
├── authentication_request.rs
├── authentication_response.rs
├── authentication_context.rs
├── authentication_method.rs
├── method_registry.rs
├── method_resolution.rs
├── authentication_result.rs
│
├── execution/
│   ├── mod.rs
│   ├── principal_resolution.rs
│   ├── credential_resolution.rs
│   ├── credential_verification.rs
│   ├── challenge_completion.rs
│   ├── factor_completion.rs
│   └── authentication_completion.rs
│
├── requirements/
│   ├── mod.rs
│   ├── security_requirement_binding.rs
│   ├── required_factor.rs
│   ├── assurance_requirement.rs
│   └── step_up_requirement.rs
│
└── outcomes/
    ├── mod.rs
    ├── authenticated.rs
    ├── additional_factor_required.rs
    ├── rejected.rs
    ├── deferred.rs
    └── indeterminate.rs
```

Authentication success shall not be equivalent to authorisation success.

An authenticated principal may still be denied access to a Book, resource or financial operation.

### 18\. Authentication methods

The architecture shall accommodate:

| Method                           | Intended support                             |
| -------------------------------- | -------------------------------------------- |
| Password                         | Existing implementation, strengthened        |
| TOTP                             | Existing implementation, unified             |
| Recovery code                    | Existing implementation, strengthened        |
| OIDC                             | Existing implementation, expanded            |
| SAML                             | Existing implementation, expanded            |
| Passkey                          | Proposed WebAuthn support                    |
| Hardware security key            | Proposed standards-based support             |
| Device-bound public key          | Proposed                                     |
| Passwordless email link          | Optional, policy-dependent                   |
| One-time communication challenge | Optional, policy-dependent                   |
| Service credential               | Proposed                                     |
| Workload credential              | Proposed                                     |
| Local offline credential         | Proposed                                     |
| OS-mediated biometric unlock     | Proposed through trusted platform facilities |

The registry shall be extensible without requiring a new identity engine for every method.

Security determines which methods are acceptable for a given operation and assurance requirement.

### PART VI — PASSWORDS, PASSKEYS AND PASSWORDLESS AUTHENTICATION

### 19\. Password authentication

The existing `password.rs` shall remain the compatibility entry point for password operations.

```text
src/passwords/
├── mod.rs
├── password_policy_binding.rs
├── password_validation.rs
├── password_normalization.rs
├── password_verification.rs
├── password_hash.rs
├── password_hash_format.rs
├── password_algorithm_registry.rs
│
├── algorithms/
│   ├── mod.rs
│   ├── bcrypt_legacy.rs
│   ├── argon2id.rs
│   └── algorithm_provider.rs
│
├── protection/
│   ├── mod.rs
│   ├── compromised_password_binding.rs
│   ├── guessable_password_validation.rs
│   ├── resource_requirements.rs
│   └── security_policy_binding.rs
│
└── lifecycle/
    ├── mod.rs
    ├── password_creation.rs
    ├── password_change.rs
    ├── password_reset.rs
    ├── password_rehash.rs
    └── legacy_migration.rs
```

### Password requirements

* Preserve existing bcrypt account compatibility.

* Support migration to approved modern password hashing profiles, including proposed Argon2id support.

* Never silently truncate passwords.

* Preserve compatibility with historical Unicode normalization behaviour.

* Version password normalization and hashing semantics.

* Never store plaintext or reversibly encrypted passwords as authentication verifiers.

* Support configurable password requirements.

* Permit password managers and password pasting.

* Avoid arbitrary periodic password changes unless justified by security requirements.

* Apply resource-aware password hashing without silently weakening security.

Algorithm selection and minimum security requirements shall follow the existing security contract.

### 20\. Passwordless authentication

```text
src/passwordless/
├── mod.rs
├── passwordless_method.rs
├── passwordless_request.rs
├── passwordless_result.rs
│
├── email/
│   ├── mod.rs
│   ├── link_request.rs
│   ├── link_challenge.rs
│   ├── link_verification.rs
│   └── delivery_binding.rs
│
├── communication_challenge/
│   ├── mod.rs
│   ├── challenge_request.rs
│   ├── challenge_verification.rs
│   └── channel_binding.rs
│
└── public_key/
    ├── mod.rs
    ├── proof_request.rs
    ├── proof_verification.rs
    └── credential_binding.rs
```

Communication delivery shall reuse notifications and integrations.

Passwordless challenges must be purpose-bound, short-lived, single-use and protected against replay.

Email or telephone possession shall not automatically satisfy high-assurance authentication requirements.

### 21\. Passkeys and hardware authentication

```text
src/passkeys/
├── mod.rs
├── passkey_credential.rs
├── passkey_registry.rs
├── relying_party.rs
├── authenticator_reference.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_options.rs
│   ├── registration_challenge.rs
│   ├── attestation_binding.rs
│   └── registration_verification.rs
│
├── authentication/
│   ├── mod.rs
│   ├── authentication_options.rs
│   ├── authentication_challenge.rs
│   ├── assertion_verification.rs
│   ├── origin_validation.rs
│   ├── relying_party_validation.rs
│   └── user_verification_binding.rs
│
├── authenticators/
│   ├── mod.rs
│   ├── platform_authenticator.rs
│   ├── roaming_authenticator.rs
│   ├── hardware_security_key.rs
│   └── synced_passkey.rs
│
└── lifecycle/
    ├── mod.rs
    ├── credential_registration.rs
    ├── credential_replacement.rs
    ├── credential_revocation.rs
    └── credential_recovery_binding.rs
```

WebAuthn and FIDO2 support are proposed additions, not capabilities verified in the existing repository.

Passkeys shall support applicable relying-party and origin restrictions.

The crate shall distinguish device-bound credentials from synchronised passkeys where that distinction is available and relevant to security requirements.

Biometric authentication shall use trusted operating-system or authenticator facilities. Vimbai shall not unnecessarily collect fingerprint images, facial images or biometric templates.

### PART VII — MULTIFACTOR AUTHENTICATION

### 22\. Unified MFA architecture

```text
src/multifactor/
├── mod.rs
├── factor.rs
├── factor_type.rs
├── factor_registry.rs
├── factor_binding.rs
├── factor_status.rs
├── multifactor_context.rs
│
├── enrolment/
│   ├── mod.rs
│   ├── enrolment_request.rs
│   ├── pending_enrolment.rs
│   ├── possession_confirmation.rs
│   ├── enrolment_activation.rs
│   └── enrolment_result.rs
│
├── verification/
│   ├── mod.rs
│   ├── factor_verification.rs
│   ├── factor_independence.rs
│   ├── factor_completion.rs
│   ├── replay_prevention.rs
│   └── verification_result.rs
│
├── methods/
│   ├── mod.rs
│   ├── totp_binding.rs
│   ├── passkey_binding.rs
│   ├── hardware_key_binding.rs
│   ├── recovery_code_binding.rs
│   └── device_proof_binding.rs
│
├── step_up/
│   ├── mod.rs
│   ├── requirement_binding.rs
│   ├── step_up_challenge.rs
│   ├── step_up_completion.rs
│   └── assurance_update.rs
│
└── lifecycle/
    ├── mod.rs
    ├── factor_activation.rs
    ├── factor_replacement.rs
    ├── factor_suspension.rs
    ├── factor_revocation.rs
    └── recovery_binding.rs
```

### 23\. Mandatory correction of existing MFA

**As built, 2026-12-26.** `mfa.rs` no longer accepts arbitrary six-digit codes. It verifies through `totp.rs`, uses the server's clock, spends each
code and challenge once, and stops for 15 minutes after five wrong codes. Still to do from the table below: verify before replacing an enrolment,
a versioned challenge lifetime, a configurable recovery-code profile, and one factor lifecycle in place of two. What follows is the original finding.

The actual `mfa.rs` documents and tests the legacy behaviour of accepting arbitrary six-digit codes.

The existing `totp.rs`, however, implements RFC 6238 functionality and reports the matched time step so callers can prevent reuse.

The corrected architecture shall use that authoritative implementation.

| Existing behaviour                        | Required production behaviour                    |
| ----------------------------------------- | ------------------------------------------------ |
| Six-digit format accepted as verification | Cryptographically verify the actual TOTP         |
| Enrolment replaces existing factor        | Verify and authorise replacement                 |
| Challenge consumed after success          | Atomically consume valid challenge               |
| Incorrect code permits retry              | Apply authoritative attempt restrictions         |
| Five-minute challenge constant            | Versioned, security-approved challenge lifetime  |
| Eight backup codes                        | Configurable approved recovery-code profile      |
| Time supplied through request             | Trusted runtime time, not client-controlled time |
| Separate MFA implementations              | One authoritative factor lifecycle               |

The existing test that expects arbitrary six-digit acceptance must be replaced with tests that reject invalid authentication codes.

Compatibility must never preserve an authentication bypass.

### 24\. TOTP ownership

```text
src/totp.rs
```

The existing TOTP implementation shall remain authoritative for its supported protocol.

It already includes:

* Secret generation.

* Base32 encoding and decoding.

* HOTP calculation.

* TOTP calculation.

* Time-step verification.

* Clock-drift handling.

* Matched-step reporting.

* Provisioning URI generation.

* Published test-vector verification.

The implementation shall be reviewed and integrated rather than independently recreated under `multifactor/`.

Protocol constants such as standard TOTP parameters may remain defined by supported interoperability profiles. Configurable operational limits and protocol-defined constants must not be confused.

### 25\. Step-up authentication

Step-up authentication shall allow security to require stronger or more recent authentication before a sensitive operation.

Examples include:

| Operation                               | Possible authentication requirement  |
| --------------------------------------- | ------------------------------------ |
| Change password                         | Recent authentication                |
| Replace MFA factor                      | Existing factor or approved recovery |
| Export encrypted Book                   | Additional authentication evidence   |
| Change Book ownership                   | Security-defined step-up             |
| Change organisation administrator       | Strong authentication                |
| Authorise sensitive financial operation | Applicable security requirement      |
| Access restricted identity documents    | Appropriate authentication assurance |

Platform identity executes the required authentication challenge.

Security determines whether step-up is required and whether the resulting evidence satisfies the protective policy.

### PART VIII — CHALLENGE MANAGEMENT

### 26\. Authentication challenges

```text
src/challenges/
├── mod.rs
├── challenge.rs
├── challenge_id.rs
├── challenge_type.rs
├── challenge_registry.rs
├── challenge_context.rs
├── challenge_binding.rs
├── challenge_purpose.rs
│
├── issuance/
│   ├── mod.rs
│   ├── challenge_request.rs
│   ├── challenge_generation.rs
│   └── challenge_issuance.rs
│
├── verification/
│   ├── mod.rs
│   ├── challenge_validation.rs
│   ├── challenge_expiry.rs
│   ├── challenge_attempt.rs
│   └── challenge_completion.rs
│
└── lifecycle/
    ├── mod.rs
    ├── pending.rs
    ├── consumption.rs
    ├── cancellation.rs
    ├── expiration.rs
    └── reconciliation.rs
```

Every authentication challenge shall be bound to its intended principal, purpose, authority and relevant authentication context.

A challenge issued for MFA enrolment must not be reusable for password reset, session creation or financial-operation step-up.

Concurrent verification attempts must not consume the same single-use challenge successfully more than once.

### PART IX — SESSION INFRASTRUCTURE

### 27\. Unified session architecture

```text
src/sessions/
├── mod.rs
├── session.rs
├── session_id.rs
├── session_registry.rs
├── session_context.rs
├── session_status.rs
├── session_reference.rs
│
├── establishment/
│   ├── mod.rs
│   ├── session_request.rs
│   ├── authentication_binding.rs
│   ├── session_creation.rs
│   └── session_result.rs
│
├── validation/
│   ├── mod.rs
│   ├── session_validation.rs
│   ├── account_status_binding.rs
│   ├── credential_status_binding.rs
│   ├── expiry_validation.rs
│   ├── revocation_validation.rs
│   └── security_requirement_binding.rs
│
├── renewal/
│   ├── mod.rs
│   ├── session_renewal.rs
│   ├── session_rotation.rs
│   ├── renewal_validation.rs
│   └── concurrent_renewal.rs
│
├── lifecycle/
│   ├── mod.rs
│   ├── activation.rs
│   ├── restriction.rs
│   ├── suspension.rs
│   ├── expiration.rs
│   ├── revocation.rs
│   └── termination.rs
│
└── management/
    ├── mod.rs
    ├── active_sessions.rs
    ├── session_projection.rs
    ├── revoke_session.rs
    ├── revoke_all_sessions.rs
    └── session_cleanup.rs
```

### 28\. Existing session implementation

The actual `session.rs` already supports:

| Capability                      | Existing support |
| ------------------------------- | ---------------- |
| Absolute session lifetime       | Yes              |
| Idle expiration                 | Yes              |
| Token rotation on use           | Yes              |
| Per-user session caps           | Yes              |
| Optional address binding        | Yes              |
| Session revocation              | Yes              |
| Revocation of all user sessions | Yes              |
| Expired-session pruning         | Yes              |
| Session audit events            | Yes              |

These capabilities shall be preserved and expanded.

The existing account-token and SSO-session implementations must converge on compatible authentication state and revocation semantics.

A suspended account must not retain unrestricted access merely because its previously issued token has not expired.

### 29\. Session policy ownership

Platform identity owns session state and lifecycle execution.

Security owns applicable protective requirements, including:

* Required authentication freshness.

* Permitted session lifetime.

* Idle restrictions.

* Concurrent session restrictions.

* Device-related restrictions.

* Conditions requiring session revocation.

* Conditions requiring additional authentication.

The existing `SessionPolicy` shall become a resolved execution-policy representation where appropriate, rather than a competing general security-policy authority.

### PART X — AUTHENTICATION TOKENS

### 30\. Token architecture

```text
src/tokens/
├── mod.rs
├── token.rs
├── token_type.rs
├── token_registry.rs
├── token_reference.rs
├── token_context.rs
│
├── access/
│   ├── mod.rs
│   ├── access_token.rs
│   ├── issuance.rs
│   ├── validation.rs
│   └── audience_binding.rs
│
├── refresh/
│   ├── mod.rs
│   ├── refresh_token.rs
│   ├── token_family.rs
│   ├── issuance.rs
│   ├── rotation.rs
│   ├── reuse_detection.rs
│   └── revocation.rs
│
├── challenge/
│   ├── mod.rs
│   ├── challenge_token.rs
│   ├── purpose_binding.rs
│   └── validation.rs
│
├── issuance/
│   ├── mod.rs
│   ├── issuance_request.rs
│   ├── issuer_binding.rs
│   ├── signing_provider.rs
│   └── issuance_result.rs
│
└── validation/
    ├── mod.rs
    ├── signature_validation.rs
    ├── issuer_validation.rs
    ├── audience_validation.rs
    ├── time_validation.rs
    ├── token_type_validation.rs
    ├── session_binding.rs
    └── revocation_binding.rs
```

Refresh-token support and token-family rotation are proposed extensions requiring implementation and verification.

### 31\. Existing token implementation

The inspected `accounts.rs` contains:

```text
issue_access_token()
issue_mfa_token()
verify_token()
```

It currently defines a one-hour access-token lifetime and a five-minute MFA-token lifetime, and issues HS256 compact JWS tokens.

These interfaces shall be migrated through controlled compatibility.

Production token requirements shall include:

* Explicit token purpose.

* Trusted issuer.

* Intended audience.

* Validity interval.

* Principal reference.

* Applicable session reference.

* Authentication evidence reference.

* Approved signing algorithm.

* Appropriate revocation semantics.

MFA challenge tokens must never be accepted as ordinary access tokens.

### 32\. Permissions inside tokens

The existing account implementation places role and permission information inside access tokens.

This requires careful reconciliation with the existing RBAC and ABAC crates.

| Information                     | Treatment                                        |
| ------------------------------- | ------------------------------------------------ |
| Principal identifier            | Authentication claim                             |
| Authentication method           | Authentication claim                             |
| Authentication time             | Authentication claim                             |
| Session reference               | Authentication claim                             |
| External group membership       | Verified external claim                          |
| Vimbai roles                    | Authoritative RBAC result or versioned reference |
| Effective permissions           | Authoritative access-control result              |
| Current protective restrictions | Security decision                                |

A token containing historical permissions must not override current permission revocation or security restrictions.

Legacy permission claims may remain for compatibility, but must not become an independent authorisation authority.

### PART XI — CLAIMS AND AUTHENTICATION EVIDENCE

### 33\. Identity claims

```text
src/claims.rs

src/claims/
├── claim.rs
├── claim_type.rs
├── claim_registry.rs
├── claim_source.rs
├── claim_provenance.rs
├── claim_validity.rs
├── claim_mapping.rs
│
├── standard/
│   ├── mod.rs
│   ├── subject.rs
│   ├── issuer.rs
│   ├── audience.rs
│   ├── authentication_time.rs
│   ├── authentication_methods.rs
│   └── authentication_context.rs
│
├── external/
│   ├── mod.rs
│   ├── external_claim.rs
│   ├── group_claim.rs
│   ├── contact_claim.rs
│   └── custom_claim.rs
│
└── validation/
    ├── mod.rs
    ├── required_claims.rs
    ├── issuer_validation.rs
    ├── audience_validation.rs
    ├── nonce_validation.rs
    ├── time_validation.rs
    └── claim_consistency.rs
```

Claims must retain their issuer, provenance and validation status.

An externally verified email claim does not establish legal identity. An external group claim does not automatically establish Vimbai permissions.

### 34\. Authentication evidence

```text
src/authentication_evidence/
├── mod.rs
├── authentication_evidence.rs
├── evidence_reference.rs
├── authentication_event_reference.rs
├── principal_binding.rs
├── credential_binding.rs
├── session_binding.rs
├── method_evidence.rs
├── factor_evidence.rs
├── provider_evidence.rs
├── authentication_time.rs
├── assurance_facts.rs
├── freshness.rs
├── evidence_validity.rs
├── evidence_revocation.rs
└── security_evidence_binding.rs
```

Platform identity shall produce authoritative authentication facts.

Security shall consume those facts and determine whether they satisfy applicable security requirements.

Illustrative authentication evidence:

```text
AuthenticationEvidence
├── Principal reference
├── Authentication authority
├── Authentication method
├── Verified factors
├── Authentication time
├── Credential reference
├── Session reference
├── Provider reference
├── Validity information
├── Applicable limitations
└── Evidence provenance
```

The actual data contract must be reconciled with the existing local `SECURITY_CONTRACT.md`.

### PART XII — IDENTITY PROVIDERS AND FEDERATION

### 35\. Provider architecture

```text
src/providers/
├── mod.rs
├── provider.rs
├── provider_type.rs
├── provider_descriptor.rs
├── provider_registry.rs
├── provider_configuration.rs
├── provider_capabilities.rs
├── provider_resolution.rs
├── provider_status.rs
├── trust_reference.rs
│
├── registration/
│   ├── mod.rs
│   ├── registration_request.rs
│   ├── configuration_validation.rs
│   ├── authority_binding.rs
│   └── registration_result.rs
│
├── adapters/
│   ├── mod.rs
│   ├── local_provider.rs
│   ├── oidc_provider.rs
│   ├── saml_provider.rs
│   └── custom_provider.rs
│
└── lifecycle/
    ├── mod.rs
    ├── activation.rs
    ├── configuration_revision.rs
    ├── key_update_binding.rs
    ├── suspension.rs
    └── retirement.rs
```

The existing `provider.rs` and `idp.rs` shall be reconciled into one provider registry.

The registry must not require source-code changes whenever a new standards-compatible identity provider is configured.

Provider-specific branding must not determine authentication semantics.

### 36\. Authentication federation

```text
src/federation/
├── mod.rs
├── federation_context.rs
├── federation_registry.rs
├── federation_authority.rs
├── issuer_namespace.rs
├── external_subject.rs
├── federated_principal.rs
│
├── mapping/
│   ├── mod.rs
│   ├── subject_mapping.rs
│   ├── account_mapping.rs
│   ├── claim_mapping.rs
│   └── group_mapping_binding.rs
│
├── exchange/
│   ├── mod.rs
│   ├── authentication_request.rs
│   ├── assertion_exchange.rs
│   ├── token_exchange.rs
│   └── authentication_result.rs
│
└── lifecycle/
    ├── mod.rs
    ├── federation_registration.rs
    ├── federation_update.rs
    ├── federation_suspension.rs
    └── federation_termination.rs
```

Federated identities shall be namespaced by trusted issuer and subject identifier.

Two providers returning the same email address or subject string must not automatically establish the same Vimbai account.

Economic identity federation remains the responsibility of `domains/identity/`.

### 37\. Sovereign authentication

Vimbai shall support independent authentication authorities across deployments.

Personal device

Local authentication authority

Self-hosted company

Organisation-controlled authority

Government deployment

Independent institutional authority

Hosted deployment

Configured hosted authority

Optional standards-based federation

Independent authorities exchange authentication evidence under approved trust arrangements.

No mandatory global account database shall be required for independent Vimbai installations.

### PART XIII — AUTHENTICATION PROTOCOLS

### 38\. Protocol architecture

```text
src/protocols/
├── mod.rs
├── protocol.rs
├── protocol_registry.rs
├── protocol_capabilities.rs
├── protocol_version.rs
│
├── oidc/
│   ├── mod.rs
│   ├── discovery_binding.rs
│   ├── authentication_request.rs
│   ├── authorization_response.rs
│   ├── id_token_validation.rs
│   ├── nonce_validation.rs
│   ├── claims_mapping.rs
│   └── logout_binding.rs
│
├── oauth2/
│   ├── mod.rs
│   ├── authorization_code.rs
│   ├── pkce.rs
│   ├── client_credentials.rs
│   ├── token_exchange.rs
│   ├── redirect_validation.rs
│   └── protocol_errors.rs
│
├── saml/
│   ├── mod.rs
│   ├── assertion_binding.rs
│   ├── metadata.rs
│   ├── response_validation.rs
│   ├── signature_validation.rs
│   ├── canonicalization_provider.rs
│   ├── audience_validation.rs
│   ├── recipient_validation.rs
│   └── replay_prevention.rs
│
├── jose/
│   ├── mod.rs
│   ├── jwt_binding.rs
│   ├── jws_binding.rs
│   ├── jwk_binding.rs
│   ├── jwks_binding.rs
│   ├── algorithm_binding.rs
│   └── verification_binding.rs
│
└── webauthn/
    ├── mod.rs
    ├── registration_binding.rs
    ├── authentication_binding.rs
    ├── authenticator_data.rs
    ├── client_data.rs
    ├── assertion_validation.rs
    └── protocol_errors.rs
```

Existing protocol files shall remain authoritative during migration. New nested files must delegate to or replace existing implementations through an approved migration, not maintain parallel protocol engines.

### 39\. OpenID Connect

OIDC support shall enforce the applicable protocol requirements for:

* Trusted issuer discovery.

* Audience validation.

* Nonce validation.

* Signature verification.

* Token validity.

* Authorised redirect destinations.

* Authentication response correlation.

* Appropriate distinction between ID tokens and access tokens.

The existing design deliberately leaves HTTP retrieval to the caller. That separation shall be preserved.

Provider-supplied URLs must not become automatically trusted network destinations.

### 40\. OAuth 2.0

OAuth 2.0 support shall distinguish authorisation delegation from user authentication.

Proposed support may include authorisation code flows with PKCE, service client credentials and approved token exchange profiles.

The crate shall own authentication-related protocol processing. Resource authorisation, permissions and protective policy decisions remain with access-control and security.

OAuth support must not imply that Vimbai already operates a complete standards-compliant OAuth authorisation server.

### 41\. SAML

The existing `saml.rs` verifies signatures over supplied assertion bytes.

Its documentation explicitly states that canonicalisation for enveloped signatures inside larger XML documents is not implemented.

The expanded implementation shall address:

| Requirement                    | Direction                      |
| ------------------------------ | ------------------------------ |
| Assertion signature            | Preserve and strengthen        |
| XML canonicalisation           | Use a verified implementation  |
| Signature wrapping resistance  | Mandatory                      |
| Issuer validation              | Mandatory                      |
| Audience validation            | Mandatory                      |
| Recipient validation           | Applicable profile requirement |
| Request correlation            | Mandatory where applicable     |
| Replay prevention              | Mandatory                      |
| XML resource limits            | Configurable and enforced      |
| Unsupported signature profiles | Explicit rejection             |

No unsupported SAML profile shall be represented as successfully verified.

### 42\. JOSE

The existing `jose.rs` supports several HMAC, RSA, RSA-PSS and ES256 algorithm variants.

The expanded architecture shall retain explicit algorithm allowlists and prevent algorithm-confusion vulnerabilities.

Additional algorithms shall only be enabled after:

* Security approval.

* Correct implementation.

* Key-type compatibility validation.

* Published test-vector verification.

* Interoperability testing.

* Dependency review.

The crate must not implement its own cryptographic primitives when approved implementations already exist.

### PART XIV — ACCOUNT LINKING AND PROVISIONING

### 43\. Account linking

```text
src/account_linking/
├── mod.rs
├── account_link.rs
├── link_request.rs
├── link_context.rs
├── link_evidence.rs
├── link_validation.rs
├── external_account_link.rs
├── local_account_link.rs
├── economic_identity_reference.rs
├── duplicate_link_detection.rs
├── unlink_request.rs
├── unlink_validation.rs
└── link_history.rs
```

Account linking must require appropriate evidence of control over the relevant identities.

An attacker must not be able to take over an existing account by presenting a matching email address from another provider.

The economic identity association shall be optional and governed by application orchestration.

### 44\. Account provisioning

The crate shall accommodate authorised account creation through:

| Provisioning method                 | Responsibility                        |
| ----------------------------------- | ------------------------------------- |
| Local registration                  | Platform identity                     |
| Invitation-based registration       | Identity with tenancy binding         |
| Federated just-in-time provisioning | Identity with approved policies       |
| Enterprise directory provisioning   | Identity with integrations            |
| SCIM-compatible provisioning        | Proposed identity protocol support    |
| Service provisioning                | Platform identity                     |
| Bulk institutional provisioning     | Identity with runtime and application |

Organisational membership and Book permissions must not be automatically inferred from account provisioning.

### PART XV — NON-HUMAN IDENTITIES

### 45\. Service identities

```text
src/service_identity/
├── mod.rs
├── service_principal.rs
├── service_registry.rs
├── service_reference.rs
├── service_registration.rs
├── service_credential.rs
├── client_authentication.rs
├── service_assertion.rs
├── service_session.rs
├── credential_rotation.rs
├── service_revocation.rs
└── authentication_evidence.rs
```

Service identities shall support authorised API clients, integrations, backend services and independent infrastructure components.

Services shall have their own authentication credentials and independently assigned permissions.

### 46\. Device identities

```text
src/device_identity/
├── mod.rs
├── device_principal.rs
├── device_reference.rs
├── device_registration.rs
├── device_credential.rs
├── device_key_binding.rs
├── device_proof.rs
├── device_authentication.rs
├── device_attestation_binding.rs
├── device_status_binding.rs
├── device_revocation.rs
└── authentication_evidence.rs
```

Platform identity shall establish proof of device identity.

Security shall determine device trust, device restrictions and whether the device satisfies protective requirements.

Offline-sync shall continue to own synchronisation-specific device checkpoints and replication state.

### 47\. Workload identities

```text
src/workload_identity/
├── mod.rs
├── workload_principal.rs
├── workload_reference.rs
├── workload_registration.rs
├── workload_credential.rs
├── workload_assertion.rs
├── workload_authentication.rs
├── workload_validity.rs
├── workload_revocation.rs
└── authentication_evidence.rs
```

Workload identities shall support temporary and persistent runtime workloads.

They must not automatically inherit the complete permissions of the human or service that initiated them.

### 48\. Automation and intelligence identities

```text
src/automation_identity/
├── mod.rs
├── automation_principal.rs
├── automation_reference.rs
├── automation_registration.rs
├── automation_credential.rs
├── initiating_actor_reference.rs
├── delegated_authority_binding.rs
├── execution_authentication.rs
├── automation_revocation.rs
└── authentication_evidence.rs
```

This shall support authentication for:

* Scheduled accounting processes.

* Automated financial reporting.

* Document processing.

* Synchronisation workers.

* Vimbai Intelligence.

* Authorised AI agents.

* External automation systems.

Platform identity shall authenticate these actors. It shall not implement their business logic, execution scheduling or intelligence.

Delegated authority remains with the existing security and access-control infrastructure.

### PART XVI — ACCOUNT RECOVERY

### 49\. Recovery architecture

```text
src/recovery.rs

src/recovery/
├── recovery_request.rs
├── recovery_case.rs
├── recovery_method.rs
├── recovery_registry.rs
├── recovery_context.rs
├── recovery_result.rs
│
├── codes/
│   ├── mod.rs
│   ├── recovery_code.rs
│   ├── code_generation.rs
│   ├── code_storage.rs
│   ├── code_verification.rs
│   ├── code_consumption.rs
│   └── code_replacement.rs
│
├── account/
│   ├── mod.rs
│   ├── password_recovery.rs
│   ├── factor_recovery.rs
│   ├── device_loss_recovery.rs
│   └── account_access_recovery.rs
│
├── assisted/
│   ├── mod.rs
│   ├── assisted_recovery_request.rs
│   ├── recovery_evidence_binding.rs
│   ├── approval_binding.rs
│   └── assisted_recovery_result.rs
│
└── lifecycle/
    ├── mod.rs
    ├── recovery_initiation.rs
    ├── recovery_verification.rs
    ├── recovery_completion.rs
    ├── recovery_cancellation.rs
    └── reconciliation.rs
```

The existing `recovery.rs` already implements recovery codes described as single-use, shown once and stored as hashes.

These properties shall be preserved and strengthened through atomic consumption and authoritative protective restrictions.

### 50\. Recovery principles

Account recovery must not become a weaker authentication bypass.

Recovery shall distinguish:

| Recovery category                         | Authoritative owner                   |
| ----------------------------------------- | ------------------------------------- |
| Forgotten authentication password         | Platform identity                     |
| Lost MFA factor                           | Platform identity                     |
| Lost authentication device                | Platform identity                     |
| Recovery policy and protective conditions | Security                              |
| Economic identity evidence                | Domain identity                       |
| Encrypted Book decryption recovery        | Books and approved key infrastructure |
| Financial data recovery                   | Books, database and ledger components |
| Infrastructure disaster recovery          | Runtime and infrastructure            |

Recovering a Vimbai account must not automatically decrypt every encrypted Book associated with that account.

### PART XVII — OFFLINE AND LOCAL AUTHENTICATION

### 51\. Offline authentication

```text
src/offline_authentication/
├── mod.rs
├── offline_context.rs
├── offline_principal.rs
├── offline_credential.rs
├── cached_authentication_evidence.rs
├── offline_challenge.rs
├── offline_verification.rs
├── offline_session.rs
├── offline_validity.rs
├── offline_assurance_facts.rs
├── revocation_freshness.rs
├── deferred_verification.rs
├── synchronisation_binding.rs
└── reconciliation.rs
```

Vimbai must support authentication without internet connectivity where the installation and security policy permit it.

| Operation                       | Offline support                                                  |
| ------------------------------- | ---------------------------------------------------------------- |
| Local password authentication   | Supported with local verifier                                    |
| Local passkey authentication    | Supported where the local relying party and authenticator permit |
| TOTP verification               | Supported with trusted local material                            |
| Local device authentication     | Supported                                                        |
| Local session validation        | Supported                                                        |
| Remote identity-provider login  | Requires available provider or approved offline alternative      |
| Current remote revocation check | Cannot be guaranteed                                             |
| Remote account recovery         | May require connectivity                                         |
| Encrypted Book opening          | Supported with appropriate decryption credentials                |

Offline authentication shall not fabricate current external verification or revocation status.

### 52\. Local authentication

```text
src/local_authentication/
├── mod.rs
├── local_authority.rs
├── local_principal_registry.rs
├── local_credential_provider.rs
├── local_authentication_request.rs
├── local_authentication_result.rs
├── operating_system_binding.rs
├── secure_storage_binding.rs
├── local_session_binding.rs
├── device_unlock_binding.rs
└── local_recovery_binding.rs
```

A completely self-hosted or offline Vimbai installation shall be able to establish its own authentication authority.

Local authentication must not require a centrally hosted Vimbai account unless the user explicitly chooses a service that requires one.

### 53\. Offline security boundaries

Platform identity shall supply facts concerning offline authentication.

The existing security implementation shall determine:

* Permitted offline authentication methods.

* Offline validity requirements.

* Applicable restrictions.

* Required freshness of authentication evidence.

* Behaviour when revocation information becomes stale.

* Conditions requiring reconnection or step-up.

Offline-first operation must not mean unrestricted offline authorisation.

### PART XVIII — BOOKS AND ENCRYPTED FILES

### 54\. Universal Book authentication

The same authentication engine shall serve every Book type.

| Book type                  | Platform identity application                        |
| -------------------------- | ---------------------------------------------------- |
| Personal                   | Authenticate the individual                          |
| Household                  | Authenticate authorised household participants       |
| Family                     | Authenticate authorised family participants          |
| Community                  | Authenticate members and administrators              |
| Sole trader                | Authenticate proprietor and authorised staff         |
| Partnership                | Authenticate partners and authorised operators       |
| Company                    | Authenticate employees, administrators and services  |
| Cooperative                | Authenticate authorised members                      |
| Nonprofit                  | Authenticate staff, trustees and volunteers          |
| Foundation                 | Authenticate authorised institutional actors         |
| Trust                      | Authenticate authorised trustees and representatives |
| Estate                     | Authenticate authorised executors and operators      |
| Government                 | Authenticate officials and institutional services    |
| International organisation | Authenticate federated actors                        |
| Custom Book                | Configurable authentication requirements             |

Adding a new Book type must not require rewriting platform identity.

### 55\. Encrypted Book format integration

The proposed universal encrypted Book formats shall integrate with platform identity without duplicating encryption or container infrastructure.

| Format     | Platform identity responsibility                                 |
| ---------- | ---------------------------------------------------------------- |
| .vbook     | Supply applicable authentication evidence                        |
| .vbooks    | Authenticate the actor accessing the collection                  |
| .vbackup   | Authenticate authorised backup and restoration operations        |
| .vdelta    | Authenticate applicable update participants                      |
| .vdoc      | Supply authentication evidence for protected document operations |
| .vtemplate | Authenticate protected template operations where required        |

The proposed formats are architectural targets, not verified existing formats.

Platform authentication

Establish the identity of the actor.

Authorisation and security

Evaluate applicable protective requirements.

Book key access

Use the authorised decryption mechanism.

Book infrastructure

Verify and open the encrypted container.

Authentication and decryption must remain distinct.

There must not be a universal Vimbai authentication secret capable of decrypting every user's Book.

Authorised independent recovery of encrypted Books must not depend on the continued existence of a centrally hosted authentication service.

### PART XIX — SECURITY, PRIVACY AND CONFIGURATION

### 56\. Existing security implementation integration

All functionality specified in your locally implemented `SECURITY_CONTRACT.md` shall be reused.

Platform identity shall not create competing implementations of:

| Capability                    | Authoritative owner   |
| ----------------------------- | --------------------- |
| Zero-trust decision engine    | Security              |
| Security context construction | Security              |
| Risk-adaptive security        | Security              |
| Security policy evaluation    | Security              |
| Security obligations          | Security              |
| Protective approvals          | Security and workflow |
| Delegation policy             | Security              |
| Transaction security          | Security              |
| Monetary security             | Security              |
| Ledger security               | Security              |
| Book security                 | Security              |
| Offline security              | Security              |
| Cryptographic policy          | Security              |
| Key policy                    | Security              |
| Data protection               | Security              |
| Threat detection              | Security              |
| Quarantine                    | Security              |
| Incident response             | Security              |
| General security recovery     | Security              |

Identity shall provide authoritative authentication mechanisms and evidence to these existing capabilities.

### 57\. Authentication-specific privacy

```text
src/privacy/
├── mod.rs
├── account_projection.rs
├── principal_projection.rs
├── credential_metadata_projection.rs
├── session_projection.rs
├── authentication_data_minimisation.rs
├── contact_disclosure_binding.rs
├── secret_redaction.rs
├── retention_policy_binding.rs
└── account_disposal_binding.rs
```

The identity crate shall not collect unnecessary national identity numbers, passports, income declarations or other economic identity information.

Authentication logs must never contain plaintext passwords, usable tokens, MFA secrets, recovery codes or private keys.

General privacy policy and enforcement remain with authoritative security and compliance components.

### 58\. Configuration

```text
src/configuration/
├── mod.rs
├── identity_configuration.rs
├── configuration_registry.rs
├── configuration_version.rs
├── configuration_validation.rs
├── configuration_resolution.rs
├── deployment_configuration.rs
├── provider_configuration_binding.rs
├── authentication_method_configuration.rs
├── protocol_configuration.rs
├── resource_requirements.rs
└── security_configuration_binding.rs
```

Configuration shall support independent deployments without introducing competing security policy engines.

Operational parameters shall be configurable, versioned and validated against approved security requirements.

Protocol-defined constants and cryptographic safety requirements must not become arbitrarily adjustable merely to satisfy a no-hardcoding mandate.

### PART XX — PERSISTENCE, CONCURRENCY AND RECOVERY

### 59\. Persistence contracts

```text
src/persistence/
├── mod.rs
├── account_repository_contract.rs
├── credential_repository_contract.rs
├── session_repository_contract.rs
├── challenge_repository_contract.rs
├── provider_repository_contract.rs
├── recovery_repository_contract.rs
├── revision_requirements.rs
├── transaction_requirements.rs
├── uniqueness_requirements.rs
└── persistence_result.rs
```

The existing `vimbai_store` database adapter shall be reused.

Platform identity shall define authentication-specific persistence requirements but shall not implement another database engine, SQL adapter, distributed transaction coordinator or storage abstraction that duplicates an existing contract.

The existing `store.rs` and `SessionStore` must be assessed to distinguish in-memory execution state from authoritative durable authentication state.

### 60\. Concurrency guarantees

| Operation              | Required invariant                                         |
| ---------------------- | ---------------------------------------------------------- |
| Account registration   | Scoped identifiers remain unique                           |
| Credential enrolment   | Only valid enrolment transitions succeed                   |
| MFA verification       | Single-use evidence is consumed consistently               |
| Recovery-code use      | One successful consumption                                 |
| Session rotation       | Concurrent requests cannot corrupt session state           |
| Refresh-token rotation | Reuse is detected according to approved semantics          |
| Credential revocation  | Subsequent validation observes applicable revocation state |
| Password replacement   | Old credential validity is updated consistently            |
| Provider configuration | Verification uses a consistent configuration revision      |
| Account linking        | Conflicting links cannot silently take over an account     |

Atomicity and isolation shall reuse database-adapter capabilities.

Concurrency requirements must be specified at the authentication-domain level without introducing competing locking infrastructure.

### 61\. Failure isolation and recovery

Authentication operations shall safely handle:

* Power loss.

* Interrupted registration.

* Interrupted MFA enrolment.

* Interrupted password changes.

* Interrupted recovery-code consumption.

* Interrupted session rotation.

* Provider unavailability.

* Database transaction failure.

* Network partition.

* Uncertain external authentication responses.

An interrupted operation must not produce a successful authentication result without sufficient authoritative evidence.

Failures affecting one identity provider or organisation must not unnecessarily disable unrelated identity authorities.

### PART XXI — CROSS-COMPONENT INTEGRATION

### 62\. Integration directory

```text
src/integration/
├── mod.rs
│
├── domain_identity/
│   ├── mod.rs
│   ├── economic_subject_reference.rs
│   ├── identity_association.rs
│   └── recovery_evidence_binding.rs
│
├── security/
│   ├── mod.rs
│   ├── security_requirement_reference.rs
│   ├── authentication_evidence_binding.rs
│   ├── step_up_requirement_binding.rs
│   ├── session_restriction_binding.rs
│   ├── recovery_requirement_binding.rs
│   └── cryptographic_provider_binding.rs
│
├── access_control/
│   ├── mod.rs
│   ├── principal_reference.rs
│   ├── authenticated_attribute_binding.rs
│   ├── external_group_binding.rs
│   └── permission_reference.rs
│
├── tenancy/
│   ├── mod.rs
│   ├── organisation_reference.rs
│   ├── membership_binding.rs
│   └── invitation_binding.rs
│
├── books/
│   ├── mod.rs
│   ├── book_reference.rs
│   ├── authentication_requirement_binding.rs
│   ├── container_access_binding.rs
│   └── recovery_binding.rs
│
├── documents/
│   ├── mod.rs
│   ├── authenticated_actor_reference.rs
│   └── authentication_evidence_reference.rs
│
├── offline_sync/
│   ├── mod.rs
│   ├── authenticated_device_reference.rs
│   ├── authentication_state_binding.rs
│   └── reconciliation_binding.rs
│
├── notifications/
│   ├── mod.rs
│   ├── verification_delivery_binding.rs
│   └── account_event_binding.rs
│
├── integrations/
│   ├── mod.rs
│   ├── provider_transport_binding.rs
│   ├── discovery_retrieval_binding.rs
│   └── keyset_retrieval_binding.rs
│
└── audit/
    ├── mod.rs
    ├── authentication_event_reference.rs
    └── evidence_binding.rs
```

These are candidate identity-specific integration bindings. Existing compatible interfaces must be reused directly rather than wrapped unnecessarily.

Application orchestration shall coordinate components without creating circular dependencies.

### 63\. Ledger-core boundary

Platform identity must never implement:

* Ledger accounts.

* Journal entries.

* Debit and credit validation.

* Monetary arithmetic.

* Financial posting.

* Ledger integrity chains.

* Accounting recognition.

* Financial period management.

* Transaction reconciliation.

* Financial statement generation.

It shall supply authenticated principal references and applicable authentication evidence.

The ledger shall remain independently responsible for its financial invariants.

Even a successfully authenticated administrator must not be able to bypass ledger correctness.

### 64\. End-to-end protected operation

Platform identity

Authenticate the principal and produce authentication evidence.

Tenancy and Books

Resolve the applicable organisational and Book boundaries.

Access-control

Determine applicable role and attribute permissions.

Security

Evaluate protective requirements and obligations.

Application

Coordinate the authorised operation.

Authoritative business domain

Execute the applicable business operation.

Ledger-core, when applicable

Enforce financial invariants and authoritative posting.

Database and events

Persist results and publish authorised evidence.

Illustrative component flow. Actual enforcement and transaction boundaries shall follow verified application and security contracts.

### PART XXII — EVENTS, DIAGNOSTICS AND INTERNATIONALISATION

### 65\. Authentication events

```text
src/events/
├── mod.rs
├── authentication_event.rs
├── account_registered.rs
├── account_activated.rs
├── authentication_succeeded.rs
├── authentication_rejected.rs
├── credential_enrolled.rs
├── credential_replaced.rs
├── credential_revoked.rs
├── factor_verified.rs
├── challenge_consumed.rs
├── session_established.rs
├── session_revoked.rs
├── recovery_completed.rs
├── provider_configuration_changed.rs
└── publication_binding.rs
```

Platform identity owns authentication-specific event semantics.

Event publication, transport, subscriptions and delivery retries shall reuse platform events.

Security evidence and general audit infrastructure shall remain authoritative for their respective responsibilities.

### 66\. Diagnostics

```text
src/diagnostics/
├── mod.rs
├── authentication_diagnostics.rs
├── provider_diagnostics.rs
├── protocol_diagnostics.rs
├── session_diagnostics.rs
├── credential_diagnostics.rs
├── configuration_diagnostics.rs
├── compatibility_diagnostics.rs
├── health_projection.rs
└── secret_redaction_binding.rs
```

Diagnostics shall support troubleshooting without disclosing usable authentication secrets or unnecessarily revealing whether accounts exist.

General monitoring and observability infrastructure must be reused.

### 67\. Internationalisation

The existing `i18n.rs` provides localisation functionality and stable message keys.

It shall be reconciled with Vimbai's authoritative shared localisation infrastructure.

Platform identity shall retain ownership of authentication-specific message definitions, including:

| Message category | Examples                                                 |
| ---------------- | -------------------------------------------------------- |
| Authentication   | Invalid credentials, additional factor required          |
| Account          | Activation required, account restricted                  |
| Credential       | Credential expired, replacement required                 |
| Session          | Session expired, session revoked                         |
| Recovery         | Recovery initiated, recovery unavailable                 |
| Provider         | Provider unavailable, unsupported authentication profile |
| Protocol         | Invalid assertion, invalid response                      |

Translations shall not alter the underlying security semantics or expose sensitive details.

### PART XXIII — MIGRATION AND COMPATIBILITY

### 68\. Migration architecture

```text
src/migration/
├── mod.rs
├── migration_plan.rs
├── legacy_account.rs
├── legacy_password_hash.rs
├── legacy_mfa_enrolment.rs
├── legacy_mfa_challenge.rs
├── legacy_recovery_code.rs
├── legacy_access_token.rs
├── legacy_session.rs
├── legacy_provider.rs
├── legacy_role_binding.rs
├── legacy_permission_binding.rs
├── migration_validation.rs
├── migration_checkpoint.rs
├── migration_receipt.rs
└── reconciliation.rs
```

### 69\. Existing implementation migration

| Existing component | Required migration                                                      |
| ------------------ | ----------------------------------------------------------------------- |
| accounts.rs        | Preserve public compatibility; extract authoritative account operations |
| password.rs        | Preserve legacy verification and versioned migration                    |
| mfa.rs             | Remove insecure verification; integrate real factor verification        |
| totp.rs            | Retain as authoritative TOTP implementation                             |
| recovery.rs        | Preserve recovery-code semantics                                        |
| session.rs         | Establish unified session lifecycle                                     |
| store.rs           | Reconcile authentication orchestration and persistence                  |
| claims.rs          | Expand authoritative claim semantics                                    |
| idp.rs             | Establish extensible provider registry                                  |
| provider.rs        | Consolidate or retire after consumer inspection                         |
| jose.rs            | Preserve verified protocol support                                      |
| saml.rs            | Complete approved SAML profiles                                         |
| crypto.rs          | Reuse approved shared primitives                                        |
| clock.rs           | Reconcile shared time contracts                                         |
| i18n.rs            | Reconcile shared localisation                                           |
| fixtures.rs        | Preserve and expand test fixtures                                       |
| tests.rs           | Correct insecure legacy expectations and expand tests                   |

Existing authentication accounts should not require unnecessary recreation during migration.

However, legacy credentials or sessions that cannot satisfy minimum security requirements may require re-enrolment or reauthentication.

### 70\. Compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_account_exports.rs
├── legacy_authentication_commands.rs
├── legacy_authentication_responses.rs
├── legacy_token_claims.rs
├── legacy_session_responses.rs
├── legacy_provider_mapping.rs
├── legacy_error_codes.rs
├── legacy_service_routes.rs
├── contract_version.rs
├── deprecation.rs
└── compatibility_validation.rs
```

The existing package and service interfaces shall be retained where safe and appropriate.

There shall be no permanent separate V2 authentication engine.

### PART XXIV — MACHINE-READABLE CONTRACTS AND CATALOGUES

### 71\. Contract structure

```text
contracts/
├── README.md
├── registry.json
│
├── schemas/
│   ├── principal.schema.json
│   ├── account.schema.json
│   ├── credential-metadata.schema.json
│   ├── authentication-request.schema.json
│   ├── authentication-result.schema.json
│   ├── authentication-evidence.schema.json
│   ├── authentication-challenge.schema.json
│   ├── session.schema.json
│   ├── token-metadata.schema.json
│   ├── provider.schema.json
│   ├── federation.schema.json
│   ├── account-link.schema.json
│   ├── recovery-request.schema.json
│   ├── recovery-result.schema.json
│   ├── device-principal.schema.json
│   ├── service-principal.schema.json
│   ├── workload-principal.schema.json
│   ├── automation-principal.schema.json
│   └── authentication-event.schema.json
│
├── requirements/
│   ├── invariants.json
│   ├── functional-requirements.json
│   ├── integration-requirements.json
│   └── acceptance-criteria.json
│
├── state_machines/
│   ├── account-lifecycle.json
│   ├── credential-lifecycle.json
│   ├── challenge-lifecycle.json
│   ├── session-lifecycle.json
│   └── recovery-lifecycle.json
│
└── compatibility/
    ├── supported-versions.json
    ├── legacy-mappings.json
    └── migration-requirements.json
```

Published contracts shall follow the repository's authoritative root contract conventions. Crate-local schemas must not duplicate those authoritative contracts.

### 72\. Configuration catalogue

```text
catalog/
├── README.md
├── registry.json
│
├── principal_types/
│   ├── human.json
│   ├── service.json
│   ├── device.json
│   ├── workload.json
│   └── automation.json
│
├── authentication_methods/
│   ├── password.json
│   ├── totp.json
│   ├── passkey.json
│   ├── recovery_code.json
│   ├── oidc.json
│   ├── saml.json
│   └── public_key.json
│
├── provider_profiles/
│   ├── local/
│   ├── oidc/
│   ├── saml/
│   └── custom/
│
├── protocol_profiles/
├── claim_definitions/
├── error_codes/
├── message_catalogues/
└── migrations/
```

Catalogues shall describe supported capabilities and configuration semantics.

They shall not become another security-policy catalogue.

### 73\. Protocol specifications

```text
specifications/
├── README.md
├── AUTHENTICATION-EVIDENCE.md
├── ACCOUNT-LIFECYCLE.md
├── CREDENTIAL-LIFECYCLE.md
├── SESSION-LIFECYCLE.md
├── TOKEN-SEMANTICS.md
├── CHALLENGE-SEMANTICS.md
├── RECOVERY-SEMANTICS.md
│
├── protocols/
│   ├── OIDC-PROFILE.md
│   ├── OAUTH2-PROFILE.md
│   ├── SAML-PROFILE.md
│   ├── JOSE-PROFILE.md
│   ├── WEBAUTHN-PROFILE.md
│   └── TOTP-PROFILE.md
│
└── interoperability/
    ├── PROVIDER-COMPATIBILITY.md
    ├── FEDERATION-COMPATIBILITY.md
    └── LEGACY-COMPATIBILITY.md
```

Each protocol specification shall identify supported standards, supported profiles, unsupported functionality, verification rules, interoperability requirements and conformance evidence.

### PART XXV — TESTING AND PERFORMANCE

### 74\. Comprehensive test architecture

```text
tests/
├── conformance/
├── integration/
├── foundation/
├── accounts/
├── credentials/
├── authentication/
├── passwords/
├── passwordless/
├── passkeys/
│
├── multifactor/
│   ├── invalid_code_rejection.rs
│   ├── totp_vectors.rs
│   ├── factor_independence.rs
│   ├── enrolment_confirmation.rs
│   ├── replay_prevention.rs
│   └── factor_replacement.rs
│
├── challenges/
│   ├── challenge_expiry.rs
│   ├── purpose_binding.rs
│   ├── principal_binding.rs
│   └── atomic_consumption.rs
│
├── sessions/
├── tokens/
├── claims/
├── providers/
├── federation/
├── account_linking/
├── recovery/
├── service_identity/
├── device_identity/
├── workload_identity/
├── automation_identity/
│
├── protocols/
│   ├── oidc/
│   ├── oauth2/
│   ├── saml/
│   ├── jose/
│   ├── webauthn/
│   └── totp/
│
├── security_integration/
├── access_control_integration/
├── domain_identity_integration/
├── tenancy_integration/
├── books_integration/
├── offline_sync_integration/
├── privacy/
├── concurrency/
├── offline/
├── recovery_scenarios/
├── fault_injection/
├── property/
├── fuzz/
├── migration/
├── compatibility/
└── scale/
```

Tests must verify authentication behaviour and relevant integration contracts without duplicating entire security, database or ledger-core test suites.

### 75\. Mandatory security verification scenarios

| Scenario                                    | Expected result                          |
| ------------------------------------------- | ---------------------------------------- |
| Arbitrary six-digit MFA code                | Rejected                                 |
| Reused TOTP time step                       | Rejected where already consumed          |
| Reused recovery code                        | Rejected                                 |
| Expired challenge                           | Rejected                                 |
| Challenge belonging to another principal    | Rejected                                 |
| MFA token presented as access token         | Rejected                                 |
| Wrong token audience                        | Rejected                                 |
| Wrong issuer                                | Rejected                                 |
| Unsupported algorithm                       | Rejected                                 |
| Invalid token signature                     | Rejected                                 |
| Suspended account                           | Applicable access rejected               |
| Revoked credential                          | Applicable authentication rejected       |
| Stale permission claim                      | Cannot bypass current authorisation      |
| Unauthorised account linking                | Rejected                                 |
| Untrusted provider discovery                | Rejected                                 |
| Unsupported SAML signature profile          | Rejected                                 |
| Client-supplied false assurance             | Rejected                                 |
| Concurrent single-use challenge consumption | At most one successful consumption       |
| Unavailable external authority              | Deferred or rejected according to policy |
| Unauthorised Book access                    | Rejected by authoritative controls       |

### 76\. Benchmarks

```text
benches/
├── account_lookup.rs
├── account_registration.rs
├── password_verification.rs
├── password_hashing.rs
├── totp_verification.rs
├── challenge_validation.rs
├── session_validation.rs
├── token_verification.rs
├── provider_resolution.rs
├── claims_validation.rs
├── concurrent_authentication.rs
└── bulk_provisioning.rs
```

Benchmarks shall measure latency, throughput, memory consumption and behaviour under concurrent workloads.

Password hashing and other intentionally expensive security operations shall be evaluated against supported hardware and security requirements.

Performance optimisation must not silently weaken authentication.

### 77\. Fixtures and examples

```text
fixtures/
├── synthetic_accounts/
├── synthetic_principals/
├── password_hash_vectors/
├── totp_vectors/
├── recovery_code_vectors/
├── jwt_vectors/
├── jwk_vectors/
├── saml_vectors/
├── webauthn_vectors/
├── provider_configurations/
├── federation_cases/
├── migration_cases/
└── offline_cases/

examples/
├── register_account.rs
├── authenticate_account.rs
├── enrol_totp.rs
├── verify_totp.rs
├── establish_session.rs
├── register_provider.rs
├── authenticate_oidc.rs
├── authenticate_service.rs
├── authenticate_offline.rs
└── recover_account.rs
```

Fixtures shall use synthetic accounts, test credentials and non-production cryptographic material.

### PART XXVI — COMPLETE DOCUMENTATION ARCHITECTURE

### 78\. Root documents

All documentation requirements discussed for domain identity shall also apply to platform identity, with authentication-specific ownership.

```text
rust/crates/platform/identity/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── IDENTITY-DESIGN.md
├── IDENTITY-CONTRACT.md
└── CHANGELOG.md
```

| Document             | Mandatory contents                                                                            |
| -------------------- | --------------------------------------------------------------------------------------------- |
| AGENTS.md            | Engineering governance, Safe Rust, dependency rules, verification and completion requirements |
| Cargo.toml           | Package identity, dependencies, features and build configuration                              |
| README.md            | Purpose, supported authentication methods, public interfaces and limitations                  |
| IDENTITY-DESIGN.md   | Complete authoritative authentication architecture                                            |
| IDENTITY-CONTRACT.md | Normative behaviour, interfaces, invariants and acceptance criteria                           |
| CHANGELOG.md         | Controlled implementation, security and compatibility history                                 |

The master design shall reference existing authoritative documents rather than reproduce their complete contents.

### 79\. Specialised documentation

```text
docs/
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_CONTRACT.md
├── DATA_MODEL.md
├── INVARIANTS.md
├── AUTHENTICATION_MODEL.md
├── SECURITY_INTEGRATION.md
├── DOMAIN_IDENTITY_INTEGRATION.md
├── ACCESS_CONTROL_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── BOOKS_INTEGRATION.md
├── DOCUMENTS_INTEGRATION.md
├── OFFLINE_INTEGRATION.md
├── FEDERATION_INTEGRATION.md
├── CRYPTOGRAPHIC_PROVIDER_INTEGRATION.md
├── PROTOCOL_CONFORMANCE.md
├── MIGRATION.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
├── READINESS.md
│
├── architecture/
├── subsystems/
├── components/
├── operations/
└── evidence/
```

### 80\. Mandatory contents of specialised documents

| Document                              | Required contents                                             |
| ------------------------------------- | ------------------------------------------------------------- |
| RESPONSIBILITY_BOUNDARIES.md          | Ownership, exclusions and prohibited duplication              |
| DEPENDENCY_CONTRACT.md                | Approved dependencies, interfaces and dependency direction    |
| DATA_MODEL.md                         | Authentication entities, relationships, state and persistence |
| INVARIANTS.md                         | Authentication invariants and traceability                    |
| AUTHENTICATION_MODEL.md               | Authentication methods, evidence and lifecycle                |
| SECURITY_INTEGRATION.md               | Existing security contract and protective requirements        |
| DOMAIN_IDENTITY_INTEGRATION.md        | Authentication/economic identity separation                   |
| ACCESS_CONTROL_INTEGRATION.md         | Authoritative roles, permissions and claims                   |
| TENANCY_INTEGRATION.md                | Organisation scope and membership boundaries                  |
| BOOKS_INTEGRATION.md                  | Book authentication and encrypted-container access            |
| DOCUMENTS_INTEGRATION.md              | Authenticated actors and document-operation evidence          |
| OFFLINE_INTEGRATION.md                | Local authentication, stale evidence and reconciliation       |
| FEDERATION_INTEGRATION.md             | Independent issuers and authentication exchange               |
| CRYPTOGRAPHIC_PROVIDER_INTEGRATION.md | Approved cryptographic interfaces and key references          |
| PROTOCOL_CONFORMANCE.md               | Supported standards, profiles and conformance evidence        |
| MIGRATION.md                          | Legacy account, credential, MFA and session migration         |
| VERIFICATION.md                       | Test procedures and acceptance evidence                       |
| IMPLEMENTATION_PLAN.md                | Dependency-first implementation sequence                      |
| READINESS.md                          | Verified readiness and unresolved blockers                    |

### 81\. Architecture documents

```text
docs/architecture/
├── OVERVIEW.md
├── PRINCIPAL_MODEL.md
├── ACCOUNT_MODEL.md
├── CREDENTIAL_MODEL.md
├── AUTHENTICATION_MODEL.md
├── MULTIFACTOR_MODEL.md
├── CHALLENGE_MODEL.md
├── SESSION_MODEL.md
├── TOKEN_MODEL.md
├── CLAIMS_MODEL.md
├── PROVIDER_MODEL.md
├── FEDERATION_MODEL.md
├── DEVICE_IDENTITY_MODEL.md
├── SERVICE_IDENTITY_MODEL.md
├── WORKLOAD_IDENTITY_MODEL.md
├── AUTOMATION_IDENTITY_MODEL.md
├── RECOVERY_MODEL.md
├── OFFLINE_MODEL.md
├── PRIVACY_MODEL.md
├── CONCURRENCY_MODEL.md
└── LIFECYCLE_MODEL.md
```

### 82\. Subsystem documents

```text
docs/subsystems/
├── FOUNDATION.md
├── CONTRACTS.md
├── SUBJECTS.md
├── ACCOUNTS.md
├── CREDENTIALS.md
├── AUTHENTICATION.md
├── PASSWORDS.md
├── PASSWORDLESS.md
├── PASSKEYS.md
├── MULTIFACTOR.md
├── CHALLENGES.md
├── SESSIONS.md
├── TOKENS.md
├── CLAIMS.md
├── PROVIDERS.md
├── PROTOCOLS.md
├── FEDERATION.md
├── SERVICE_IDENTITY.md
├── DEVICE_IDENTITY.md
├── WORKLOAD_IDENTITY.md
├── AUTOMATION_IDENTITY.md
├── ACCOUNT_LINKING.md
├── ACCOUNT_LIFECYCLE.md
├── RECOVERY.md
├── OFFLINE_AUTHENTICATION.md
├── LOCAL_AUTHENTICATION.md
├── AUTHENTICATION_EVIDENCE.md
├── PRIVACY.md
├── CONFIGURATION.md
├── PERSISTENCE.md
├── INTEGRATION.md
├── EVENTS.md
├── MIGRATION.md
├── COMPATIBILITY.md
└── DIAGNOSTICS.md
```

### 83\. Individual source-file documentation

The component documentation tree shall mirror every approved implementation path.

```text
docs/components/
├── LIB-CONTRACT.md
├── ACCOUNTS-CONTRACT.md
├── CLAIMS-CONTRACT.md
├── CLOCK-CONTRACT.md
├── CRYPTO-CONTRACT.md
├── DISCOVERY-CONTRACT.md
├── ERROR-CONTRACT.md
├── FIXTURES-CONTRACT.md
├── I18N-CONTRACT.md
├── IDP-CONTRACT.md
├── JOSE-CONTRACT.md
├── MFA-CONTRACT.md
├── PASSWORD-CONTRACT.md
├── PROVIDER-CONTRACT.md
├── RECOVERY-CONTRACT.md
├── SAML-CONTRACT.md
├── SESSION-CONTRACT.md
├── STORE-CONTRACT.md
├── TESTS-CONTRACT.md
├── TOTP-CONTRACT.md
│
├── foundation/
│   ├── DESIGN.md
│   ├── MOD-CONTRACT.md
│   ├── PRINCIPAL-ID-CONTRACT.md
│   ├── ACCOUNT-ID-CONTRACT.md
│   └── CREDENTIAL-ID-CONTRACT.md
│
├── authentication/
│   ├── DESIGN.md
│   ├── MOD-CONTRACT.md
│   ├── AUTHENTICATION-REQUEST-CONTRACT.md
│   ├── AUTHENTICATION-RESULT-CONTRACT.md
│   ├── execution/
│   ├── requirements/
│   └── outcomes/
│
├── multifactor/
│   ├── DESIGN.md
│   ├── enrolment/
│   ├── verification/
│   ├── methods/
│   ├── step_up/
│   └── lifecycle/
│
└── ... # Mirror all remaining approved source paths
```

The ellipsis represents a documentation mapping requirement, not completed individual documents.

Every source file, including existing files, shall have an authoritative implementation contract before the applicable design freeze.

### 84\. Mandatory file-level contract sections

| Section             | Required content                           |
| ------------------- | ------------------------------------------ |
| PURPOSE             | Exact file responsibility                  |
| STATUS              | Actual readiness and implementation status |
| OWNERSHIP           | Authoritative owner                        |
| SCOPE               | Included functionality                     |
| NON_SCOPE           | Explicit exclusions                        |
| DEPENDENCIES        | Approved dependencies                      |
| CONSUMERS           | Known consumers                            |
| PUBLIC_INTERFACES   | Types, functions, traits and methods       |
| INPUTS              | Input semantics and validation             |
| OUTPUTS             | Output guarantees                          |
| PRECONDITIONS       | Required conditions                        |
| POSTCONDITIONS      | Successful-operation guarantees            |
| INVARIANTS          | Conditions that must remain true           |
| ALGORITHMS          | Processing semantics                       |
| STATE_TRANSITIONS   | Permitted lifecycle transitions            |
| PERSISTENCE         | Storage requirements                       |
| ATOMICITY           | Transaction requirements                   |
| CONCURRENCY         | Concurrent-operation behaviour             |
| IDEMPOTENCY         | Repeated-operation semantics               |
| DETERMINISM         | Reproducible verification                  |
| SECURITY            | Existing security contract references      |
| PRIVACY             | Secret protection and minimisation         |
| OFFLINE_BEHAVIOUR   | Disconnected-operation requirements        |
| RESOURCE_BEHAVIOUR  | CPU, memory and storage requirements       |
| SCALABILITY         | Supported growth characteristics           |
| FAILURE_MODES       | Errors and failure handling                |
| RECOVERY            | Reconciliation requirements                |
| COMPATIBILITY       | Historical interface support               |
| OBSERVABILITY       | Permitted diagnostics                      |
| TESTS               | Mandatory verification scenarios           |
| ACCEPTANCE_CRITERIA | Conditions for implementation completion   |
| FREEZE_CRITERIA     | Conditions for design approval             |
| TRACEABILITY        | Requirement and evidence references        |

Non-applicable sections must explicitly state their non-applicability.

### PART XXVII — NORMATIVE INVARIANTS

### 85\. Authentication invariants

| Requirement ID | Mandatory invariant                                                       |
| -------------- | ------------------------------------------------------------------------- |
| PID-INV-001    | Every authenticated principal has a valid identity reference              |
| PID-INV-002    | Authentication cannot independently grant permissions                     |
| PID-INV-003    | Invalid credentials cannot establish authentication                       |
| PID-INV-004    | MFA requires actual factor verification                                   |
| PID-INV-005    | Single-use challenges cannot be consumed repeatedly                       |
| PID-INV-006    | Recovery codes cannot be successfully reused                              |
| PID-INV-007    | Tokens remain bound to their intended purpose                             |
| PID-INV-008    | Token issuer and audience must be validated                               |
| PID-INV-009    | Unsupported algorithms are rejected                                       |
| PID-INV-010    | Revoked credentials cannot establish new authentication                   |
| PID-INV-011    | Applicable session revocation must be enforced                            |
| PID-INV-012    | Account linking requires sufficient authoritative evidence                |
| PID-INV-013    | Authentication secrets must not appear in ordinary projections            |
| PID-INV-014    | Client assertions cannot establish trusted authentication assurance       |
| PID-INV-015    | External identities remain issuer-namespaced                              |
| PID-INV-016    | Account recovery cannot bypass protective requirements                    |
| PID-INV-017    | Authentication and economic identity remain distinct                      |
| PID-INV-018    | Authentication and Book decryption remain distinct                        |
| PID-INV-019    | Offline authentication represents freshness limitations                   |
| PID-INV-020    | Interrupted operations cannot fabricate authentication success            |
| PID-INV-021    | Current authorisation cannot be overridden by stale token permissions     |
| PID-INV-022    | Non-human principals have independent identity references                 |
| PID-INV-023    | Identity authorities remain appropriately isolated                        |
| PID-INV-024    | Authentication operations cannot bypass ledger invariants                 |
| PID-INV-025    | Cryptographic operations reuse approved authoritative implementations     |
| PID-INV-026    | Credential replacement preserves lifecycle consistency                    |
| PID-INV-027    | Account retirement preserves required historical references               |
| PID-INV-028    | Authentication evidence retains authoritative provenance                  |
| PID-INV-029    | New authentication methods cannot bypass common verification requirements |
| PID-INV-030    | Every authentication capability has one authoritative implementation      |

These are proposed requirement identifiers and must be reconciled with Vimbai's existing requirement namespace.

### 86\. Error semantics

The expanded crate shall distinguish authentication-specific errors such as:

```text
InvalidCredentials
InvalidPrincipal
InvalidAccount
AccountRestricted
AccountSuspended
CredentialExpired
CredentialRevoked
InvalidCredential
AdditionalFactorRequired
InvalidFactor
InvalidChallenge
ChallengeExpired
ChallengeConsumed
InvalidToken
InvalidTokenPurpose
InvalidIssuer
InvalidAudience
UnsupportedAlgorithm
InvalidSignature
SessionExpired
SessionRevoked
ProviderUnavailable
UnsupportedProtocol
InvalidFederationResponse
AccountLinkConflict
RecoveryRequired
RecoveryRejected
SecurityRequirementUnsatisfied
AuthenticationDeferred
AuthenticationIndeterminate
RevisionConflict
PersistenceFailure
ResourceBudgetExceeded
UnsupportedContractVersion
```

These are proposed semantic categories, not claims about existing Rust enum variants.

Public error responses must avoid account enumeration, secret disclosure and unnecessary exposure of internal verification details.

### PART XXVIII — STANDARDS AND INTEROPERABILITY

### 87\. Applicable standards

| Standard            | Application                                     |
| ------------------- | ----------------------------------------------- |
| OpenID Connect Core | Federated authentication                        |
| OAuth 2.0           | Applicable authorisation protocol integration   |
| RFC 7636            | PKCE                                            |
| RFC 9700            | OAuth security best practices                   |
| RFC 7515            | JSON Web Signature                              |
| RFC 7517            | JSON Web Key                                    |
| RFC 7519            | JSON Web Token                                  |
| RFC 8725            | JWT security best practices                     |
| SAML 2.0            | Enterprise authentication federation            |
| WebAuthn            | Public-key authentication                       |
| FIDO2               | Passkeys and authenticators                     |
| RFC 4226            | HOTP                                            |
| RFC 6238            | TOTP                                            |
| RFC 9106            | Argon2                                          |
| SCIM 2.0            | Proposed account provisioning interoperability  |
| NIST SP 800-63      | Applicable authentication and identity guidance |
| OWASP ASVS          | Authentication verification requirements        |
| SPIFFE              | Optional workload identity interoperability     |

The applicable versions, profiles and conformance requirements shall be explicitly selected.

Listing these standards does not establish that the existing crate complies with them.

### PART XXIX — IMPLEMENTATION SEQUENCE

### 88\. Dependency-first development

| Phase | Required deliverable                                   |
| ----- | ------------------------------------------------------ |
| 1     | Complete repository governance and consumer inspection |
| 2     | Reconcile local security contract                      |
| 3     | Freeze authoritative ownership boundaries              |
| 4     | Correct insecure legacy MFA behaviour                  |
| 5     | Establish regression and security tests                |
| 6     | Authentication foundation and contracts                |
| 7     | Principal and account architecture                     |
| 8     | Credential registry and lifecycle                      |
| 9     | Password verification and migration                    |
| 10    | Unified challenge management                           |
| 11    | Unified MFA and TOTP integration                       |
| 12    | Unified session architecture                           |
| 13    | Token issuance, validation and revocation              |
| 14    | Authentication evidence                                |
| 15    | Claims and provider registry reconciliation            |
| 16    | OIDC, JOSE and SAML conformance                        |
| 17    | Account linking and federation                         |
| 18    | Passkeys and passwordless authentication               |
| 19    | Service, device and workload identities                |
| 20    | Automation and intelligence identities                 |
| 21    | Account recovery                                       |
| 22    | Local and offline authentication                       |
| 23    | Security and access-control integration                |
| 24    | Domain identity and tenancy integration                |
| 25    | Books and encrypted-container integration              |
| 26    | Persistence, concurrency and failure recovery          |
| 27    | Legacy migration and compatibility                     |
| 28    | Protocol, security and scalability verification        |
| 29    | Documentation completion                               |
| 30    | D4 readiness assessment and controlled freeze          |

The insecure legacy MFA behaviour should receive immediate attention rather than waiting for the entire expanded architecture to be implemented.

No failing code, fabricated verification result or placeholder authentication mechanism shall be accepted as completed functionality.

### PART XXX — D4 READINESS AND PRODUCTION ACCEPTANCE

### 89\. Design freeze requirements

### Platform identity design freeze checklist

Required completion evidence — not a claim of completed work.

Complete repository governance inspected

All existing identity source files fully reconciled

Gateway and runtime consumers identified

Local SECURITY_CONTRACT.md inspected

Insecure legacy MFA behaviour addressed

One authoritative MFA lifecycle

One authoritative session model

One authoritative provider registry

Role and permission ownership reconciled

No duplicate domain identity implementation

No duplicate security implementation

No duplicate ledger-core implementation

Complete approved source tree

Every source file has a corresponding contract

Machine-readable contracts reconciled

Authentication invariants specified

Protocol profiles specified

Cryptographic provider interfaces verified

Offline and revocation semantics specified

Migration and compatibility requirements specified

Concurrency and recovery semantics specified

Verification and acceptance criteria specified

All architectural blockers resolved

### 90\. Production acceptance

| Area                       | Required evidence                                  |
| -------------------------- | -------------------------------------------------- |
| Authentication correctness | Invalid credentials never establish authentication |
| MFA                        | Actual factor verification and replay prevention   |
| Password protection        | Approved hashing and secure migration              |
| Sessions                   | Correct expiry, rotation and revocation            |
| Tokens                     | Purpose, issuer, audience and signature validation |
| Federation                 | Verified issuer-scoped identity mapping            |
| Account recovery           | No authentication bypass                           |
| Privacy                    | No unnecessary credential or secret disclosure     |
| Isolation                  | No unauthorised cross-tenant identity access       |
| Concurrency                | Single-use and lifecycle invariants preserved      |
| Offline operation          | Accurate evidence freshness and limitations        |
| Security integration       | Existing protective mechanisms reused              |
| Access-control             | No stale-token authorisation bypass                |
| Books                      | Authentication remains distinct from decryption    |
| Financial integrity        | No authentication-based ledger bypass              |
| Compatibility              | Existing accounts safely migrated                  |
| Scalability                | Measured behaviour across supported deployments    |
| Resilience                 | Safe recovery from interrupted operations          |

D4 design readiness does not itself establish production security or implementation readiness.

### PART XXXI — FINAL ARCHITECTURE

### 91\. Consolidated platform identity architecture

### Vimbai Platform Identity

Universal authentication infrastructure

Principals

Human and non-human identities

Accounts

Authentication account lifecycle

Credentials

Authentication proof mechanisms

Passwords

Secure password verification

Passkeys

Public-key authentication

Multifactor

Independent factor verification

Challenges

Purpose-bound authentication proof

Sessions

Authenticated session lifecycle

Tokens

Authentication token semantics

Claims

Verified authentication facts

Providers

Extensible identity authorities

Federation

Independent authentication exchange

Service identities

API and service authentication

Device identities

Device authentication proof

Workload identities

Runtime authentication

Automation identities

Automated actor authentication

Recovery

Secure account recovery

Offline identity

Independent local authentication

Evidence

Authoritative authentication facts

Compatibility

Existing implementation preservation

Authoritative integration contracts

Application orchestration without competing implementations

Domain identity

Security

Access-control

Tenancy

Books

Documents

Offline-sync

Integrations

Database adapters

Platform events

Application

Ledger-core

### 92\. Ultimate characteristics

Vimbai Platform Identity shall be:

Universal

Privacy-first

Offline-first

Sovereign

Self-hostable

Federated

Extensible

Cryptographically verifiable

Replay-resistant

Revocable

Concurrent

Recoverable

Traceable

Resource-aware

Database-neutral

Backward-compatible

Book-aware

Security-integrated

Standards-compatible

Long-term maintainable

Human-aware

Device-aware

Service-aware

Workload-aware

Automation-aware

Independently deployable

### 93\. Repository verification status

| Assessment                                       | Status              |
| ------------------------------------------------ | ------------------- |
| Existing crate location                          | Verified            |
| Existing package manifest                        | Verified            |
| Existing source inventory                        | Verified            |
| Account authentication source                    | Inspected           |
| MFA source                                       | Inspected           |
| TOTP source                                      | Inspected           |
| Session source                                   | Inspected           |
| SSO store source                                 | Inspected           |
| Provider definitions                             | Inspected           |
| Existing authentication token interfaces         | Inspected           |
| Critical legacy MFA weakness                     | Identified          |
| Domain identity separation                       | Established         |
| Complete line-by-line audit of every source file | Pending             |
| Complete gateway and runtime consumer audit      | Pending             |
| Local security contract reconciliation           | Pending             |
| Proposed expanded architecture                   | Specified           |
| Individual file-level contracts                  | Pending             |
| Machine-readable contract implementation         | Pending             |
| Test execution                                   | Not performed       |
| Repository modifications                         | None                |
| D4 certification                                 | Not yet established |

I inspected the repository at the stated commit, including substantial portions of the existing authentication implementation. Some files were retrieved only partially, and the complete neighbouring implementations and local security contract have not been reconciled.

Consequently, this is a comprehensive proposed master design, not a fully frozen implementation specification. The new module names, proposed protocol extensions and documentation structure are architectural decisions requiring final reconciliation with repository governance.

### 94\. Final governing principle

Vimbai shall maintain one authoritative authentication infrastructure under:

```text
rust/crates/platform/identity/
```

Retaining its existing package:

```text
vimbai_sso
```

Alongside its independent economic identity domain:

```text
rust/crates/
├── platform/
│   └── identity/     # Authentication identity
│
└── domains/
    └── identity/     # Economic and legal identity
```

Platform identity proves who or what is operating Vimbai. Domain identity establishes who participates economically. Access-control determines permissions. Security determines protective conditions. Ledger-core guarantees financial correctness.

Each component shall remain authoritative within its own responsibility, allowing Vimbai to scale from a single offline individual to independent governments, enterprises and international organisations without duplicating its fundamental infrastructure.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 042 reconciliation.** Added 68 [path-mapped candidate designs](../../../../review/BATCH-042-EXACT-DESIGN-INDEX.md) and a separate [synthetic acceptance register](../../../../review/BATCH-042-ACCEPTANCE-INDEX.md). Platform Identity proves principal/admission evidence, not legal party, tenant membership, grant or financial entitlement. Maintain legacy capability boundaries until a versioned migration qualifies. Readiness remains NotRun until existing behavior and target acceptance are checked. Existing master content is retained verbatim.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md:185](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L185).

Observed source: Pinned master distinguishes verified economic relationships from platform access.

Required boundary: A platform identity status, an economic-subject relationship descriptor and a separately qualified current Book-scope decision have independent owner references and editions. Missing matching Book evidence prevents protected handoff; archive IA74 tests remain proposed, no actual credential processing or access change.

**File-specific proposed acceptance (NotRun):** Two synthetic principal descriptors share a display label; one has economic relationship observation but the owner-supplied Book-scope result is absent. The relationship remains recorded and the protected action blocked, no account/session/financial state change.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns platform authentication ownership.

## Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

## Invariants

Revision 74 source evidence: Pinned source rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md (blob 654aeb960978125dbedeb00ce7b143cac72e8053): The pinned design separates current session authority, authentication facts and account recovery from economic identity and Books decryption.

Required behavior: Strongly type current status and outcome, avoiding inferred grants from an authenticated account, known role or archived credential.

Revision 45 source observation at 2187ba166dcc (blob 654aeb960978125dbedeb00ce7b143cac72e8053): Contains platform-specific identity design separate from domain identity.
Proposed protected behavior: Separate factor enrollment, active session and recovery proof; restrict recovery from granting business write permissions.

## Integration

```text
verified scoped authority evidence
   ↓
platform authentication ownership
   ↓
authorized effect and evidence owners
```

## Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

## Determinism

Pin immutable revisions and deterministic decision inputs.

## Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

## Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

## Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

## Testing

Proposed acceptance IDs TA11, TA12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history. IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.


---




#### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md (blob 654aeb960978125dbedeb00ce7b143cac72e8053): The pinned design separates current session authority, authentication facts and account recovery from economic identity and Books decryption.

Proposed: Strongly type current status and outcome, avoiding inferred grants from an authenticated account, known role or archived credential.

Acceptance: IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history. IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.

#### Revision 74: Scoped identity, session and recovery outcome

Keep (issuer, namespace, principal_id, credential_reference, session_reference, account_revision, policy_revision, authentication_cut) distinct from the separately qualified economic subject, tenant membership and permission. Authentication evidence describes facts, not a resource grant. A current protected decision checks account and session validity, explicit revocation, evidence freshness and final Security enforcement even where old credentials have remaining lifetime.

Use a stable scoped recovery operation and durable owner outcome. Separate validated proof, proof consumed, credentials changed, authenticated session established and unrelated Book/key recovery. If an operation's reply disappears, reconcile authoritative state by that original identity without consuming proof again. Keep older evidence scoped for authorised history; neither restored snapshot nor reusable credential material grants privileges. Bind external linking to verified exact issuer/subject relationships; display equality cannot choose or merge identities.

---

## Reconciled contract: Identity crate — integration contract

> Merged unchanged from the former design overlay. It describes a design scope rather than one source file. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Identity crate — integration contract
Status: D2 candidate; target D4; unclaimed local design. Source commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. lib.rs blob 491486e9860d51f01bded373ca28700e6c6466b7.

### Authority and dependencies
Own authentication evidence, account credentials, factor lifecycle, provider trust and session state. Financial identity remains in domains/identity; authorization remains RBAC/ABAC; Book ownership remains tenancy/storage. Do not use Book membership as a substitute for authentication identity. Personal accounts need no registered organization. Canonical principal is deployment authority plus stable subject; organization membership is a separately verified relation. Exact shared ID types pending source reconciliation.

### Integration sequence
1. Validate configuration, clock, entropy, key provider and durable transaction adapter before accepting authentication.
2. Resolve principal through unique normalized login index or registered provider subject mapping. Unknown login performs equivalent bounded password verification work; ambiguous identifiers refuse.
3. Verify credentials using password, JOSE or SAML owner; never accept caller-provided verification flags. Capture credential, provider and policy revisions.
4. If required factor is outstanding, persist a purpose-bound challenge, not an access grant. MFA and recovery consume evidence exactly once.
5. In a serializable transaction recheck account status and revisions, consume challenge/replay evidence, issue session verifier and append audit outbox. Return bearer only after commit. Conflict retries require fresh evidence or idempotent receipt; never repeat a consumed challenge.
6. Each protected request validates session and current revocation/revision state, then delegates Book authorization to the enforcement boundary. No embedded role list alone grants access.

### Failure and deployment
Local authority operates independently; no compulsory central provider. Offline grants are bounded by local policy and cannot assert knowledge of remote revocations. Unknown remote trust state blocks operations requiring fresh evidence. Isolate per deployment/principal workload budgets; rate limit credential verification without global lockout. Restore must not resurrect consumed recovery codes or revoked sessions; require monotonic security epoch or invalidate restored grants. Never log credentials. Safe Rust first-party code; dependencies audited separately.

### Migration
Keep legacy wire fields only as projections. Inventory every consumer before restricting exports. Reject missing token purpose, invalid MFA, ambiguous login and stale privilege evidence; do not offer insecure fallback. Preserve compatible bcrypt verification; upgrade after successful proof. Move plaintext legacy factor material into protected storage or require verified re-enrolment. Rollback cannot reactivate insecure authentication.

### Acceptance
I1 independent deployment authenticates without central network. I2 personal principal without organization can authenticate. I3 MFA-pending grant cannot authorize Book access. I4 concurrent challenge redemption yields at most one success. I5 revocation between verification and commit prevents grant. I6 transaction failure emits no usable bearer. I7 audit outbox survives restart. I8 cross-organization access denied without membership. I9 restored snapshot cannot revive revoked grant. I10 resource exhaustion isolates unrelated principals. I11 legacy bcrypt account remains usable. I12 insecure legacy MFA tests replaced with rejection tests.

D4 blocked by actual adapter transactions, consumer audit, shared ID types, nested instructions, test inventory and dependency review. No freeze or runtime evidence claimed.
