**Status:** design specification. It is not evidence that anything described here is implemented.

### VIMBAI ACCESS CONTROL — Comprehensive System Design Specification

Repository: `Benwellonedge28/Vimbai` Architectural family: `platform/access-control/` Existing crates: RBAC and ABAC Target design readiness: D4 Implementation language: Safe Rust Design approach: Expansion, integration and preservation of existing functionality.

### 1\. Purpose

Vimbai Access Control shall provide the authoritative permission-resolution infrastructure for every Book type, organisation, user, service, device and automated actor operating within Vimbai.

It shall support granular, configurable, extensible and independently verifiable authorisation without duplicating the responsibilities of:

* `domains/security/`, including all locally implemented components specified in `SECURITY_CONTRACT.md`.

* `kernel/ledger-core/` and `kernel/ledger-services/`.

* Identity, tenancy, Books, documents, workflow and other authoritative components.

The access-control family shall determine what an actor is permitted to do, while the security crate shall determine the applicable protective conditions under which an operation may proceed.

The existing security implementation shall be reused rather than recreated.

### 2\. Actual repository discovery

I inspected the repository at commit:

`c65aa870311647b3a755494224898b54a9c720a0`

The actual repository directory uses a hyphen, not an underscore:

`rust/crates/platform/access-control/`

It is currently a crate family containing two independently registered Rust crates.

```text
rust/crates/platform/access-control/
├── abac/
│   ├── Cargo.toml
│   └── src/
│       ├── decision.rs
│       ├── lib.rs
│       ├── operator.rs
│       ├── rule.rs
│       ├── store.rs
│       └── tests.rs
│
└── rbac/
    ├── Cargo.toml
    └── src/
        ├── assignment.rs
        ├── lib.rs
        ├── permission.rs
        ├── role.rs
        ├── store.rs
        └── tests.rs
```

[Inspect the existing repository directory](https://github.com/Benwellonedge28/Vimbai/tree/c65aa870311647b3a755494224898b54a9c720a0/rust/crates/platform/access-control)

### 2.1 Security implementation status

I also attempted to retrieve:

```text
rust/crates/domains/security/SECURITY_CONTRACT.md
```

The file is not available at the inspected GitHub commit.

As you confirmed that its specified files already exist locally, this design shall treat those components as existing local functionality requiring integration, not as missing functionality requiring implementation.

Their exact interfaces cannot be independently verified until the contract and corresponding implementation are available.

### 2.2 Existing implementation evidence

| Existing file          | Responsibility                                     |
| ---------------------- | -------------------------------------------------- |
| rbac/src/assignment.rs | Role assignments, expiry and assignment validation |
| rbac/src/permission.rs | Resource/action permissions and wildcard matching  |
| rbac/src/role.rs       | Role catalogue and inheritance                     |
| rbac/src/store.rs      | RBAC facade and effective permission resolution    |
| rbac/src/tests.rs      | Existing RBAC tests                                |
| abac/src/decision.rs   | Attribute-based decision evaluation                |
| abac/src/operator.rs   | Attribute comparison operators                     |
| abac/src/rule.rs       | Rules, effects and policy definitions              |
| abac/src/store.rs      | ABAC facade and rule management                    |
| abac/src/tests.rs      | Existing ABAC tests                                |

The inspected implementation already supports role assignments, expiration, wildcard permissions, explicit denials, inheritance, attribute-based conditions, policy priorities and approval obligations.

The design shall preserve these capabilities while strengthening their correctness and integration.

### 2.3 Verified package identities

| Crate                | Existing package name |
| -------------------- | --------------------- |
| access-control/rbac/ | vimbai_rbac           |
| access-control/abac/ | vimbai_abac           |

Both currently use Rust edition 2021 and depend on `indexmap`, `serde` and `serde_json`.

Both are designed around caller-owned state without global mutable state or an independently controlled clock.

These architectural characteristics should be preserved.

### 2.4 Existing implementation concerns requiring reconciliation

The inspected source reveals several areas requiring particular attention.

| Area                   | Existing behaviour or observation       | Required direction                                                                     |
| ---------------------- | --------------------------------------- | -------------------------------------------------------------------------------------- |
| Role assignment        | Checks whether a referenced role exists | Verify organisation and Book scope compatibility                                       |
| Role insertion         | Accepts role inheritance references     | Ensure every mutation path validates inheritance cycles and boundaries                 |
| Assignment identifiers | Stored through IndexMap::insert         | Prevent unintended replacement through identifier collisions                           |
| Assignment expiry      | Zero represents no expiry               | Preserve compatibility while introducing explicit validity semantics                   |
| Permission patterns    | resource:action with wildcard matching  | Introduce controlled registration and canonical validation                             |
| ABAC attributes        | JSON-based values                       | Introduce authoritative typed attribute contracts                                      |
| ABAC type mismatch     | Reported as a non-match                 | Prevent malformed required evidence from permitting access                             |
| ABAC default           | Deny, with configurable alternative     | Prevent configuration from weakening mandatory security restrictions                   |
| Approval obligations   | Returned alongside decisions            | Require authoritative obligation satisfaction before execution                         |
| Persistence            | Caller-owned in-memory structures       | Integrate existing database infrastructure without introducing another database engine |

These are source-derived review findings, not a completed vulnerability audit.

### PART I — ARCHITECTURAL FOUNDATION

### 3\. Institutional objectives

Vimbai Access Control shall support every deployment environment and organisational structure supported by Vimbai.

This includes:

* Personal Books.

* Household Books.

* Family Books.

* Community Books.

* Sole trader Books.

* Partnership Books.

* Company Books.

* Cooperative Books.

* Non-profit Books.

* Foundation Books.

* Trust Books.

* Estate Books.

* Financial institution Books.

* Government Books.

* Municipality Books.

* International organisation Books.

* Custom and future Book types.

Adding a Book type must not require rewriting RBAC, ABAC or the underlying authorisation architecture.

### 4\. Fundamental guarantees

| Guarantee               | Requirement                                                      |
| ----------------------- | ---------------------------------------------------------------- |
| Least privilege         | Actors receive only authorised permissions                       |
| Default deny            | Absence of sufficient authority does not grant access            |
| Determinism             | Equivalent authoritative inputs produce equivalent decisions     |
| Isolation               | Permissions cannot escape their authorised boundaries            |
| Traceability            | Permission decisions have explainable origins                    |
| Extensibility           | New resources and actions can be registered                      |
| Consistency             | Every enforcement surface uses authoritative decisions           |
| Revocability            | Permission grants can be withdrawn through authorised operations |
| Temporal correctness    | Expired assignments cannot grant current permissions             |
| Inheritance correctness | Role inheritance cannot introduce invalid cycles                 |
| Resource awareness      | Evaluation adapts to available computing resources               |
| Offline compatibility   | Supported permission evaluation can operate locally              |
| Sovereignty             | Organisations control their authorised permission configurations |
| Compatibility           | Existing valid permission definitions remain usable              |
| Non-duplication         | Existing security and financial authorities are reused           |

### 5\. Authoritative responsibility matrix

| Component                              | Authoritative responsibility                                         |
| -------------------------------------- | -------------------------------------------------------------------- |
| platform/access-control/rbac/          | Role-based permission resolution                                     |
| platform/access-control/abac/          | Attribute-based permission resolution                                |
| platform/access-control/authorization/ | Proposed permission composition, only if not already owned elsewhere |
| domains/security/                      | Existing security contract and protective decisions                  |
| platform/identity/                     | Identity and authentication                                          |
| platform/tenancy/                      | Organisation membership and tenant boundaries                        |
| platform/books/                        | Book identity, lifecycle and portability                             |
| platform/documents/                    | Document management                                                  |
| domains/workflow/                      | Workflow and approval execution                                      |
| domains/audit/                         | Independent audit activities                                         |
| kernel/ledger-core/                    | Sole financial posting authority                                     |
| kernel/ledger-services/                | Ledger-facing financial services                                     |
| adapters/database/                     | Persistence and transaction guarantees                               |
| platform/offline-sync/                 | Synchronisation infrastructure                                       |
| application/                           | Cross-component orchestration                                        |

### 6\. Integration with the existing security contract

All functionality already implemented under `SECURITY_CONTRACT.md` shall remain authoritative.

Access-control must not independently recreate:

* Zero-trust evaluation.

* Security context construction.

* Data classification.

* Security policy evaluation.

* Security approvals and obligations.

* Security delegation.

* Security enforcement policies.

* Transaction security.

* Monetary security.

* Concurrency security.

* Ledger security.

* Organisation security.

* Book security.

* Offline security.

* Synchronisation security.

* Cryptographic policies.

* Key policies.

* Data protection.

* Access evidence.

* Resource security.

* Risk assessment.

* Quarantine.

* Incident response.

* Security recovery.

* Security compliance.

Where an access-control feature requires one of these capabilities, it shall consume the authoritative interface or evidence through approved integration contracts.

The precise boundary must be reconciled against your local security implementation.

### 7\. Universal authorisation architecture

Users

Services

Devices

Organisations

Automations

Agents

Identity and tenancy

Authoritative actor identity and organisational scope

### Access Control

RBAC

Role permissions

ABAC

Attribute conditions

Permission decision composition

Existing Security Engine

Protective decisions under SECURITY_CONTRACT.md

Application orchestration

Final decision and mandatory obligations

Books

Documents

Ledger

Reports

Business domains

Settings

This represents logical decision flow rather than direct Rust dependency direction.

### PART II — COMPREHENSIVE DIRECTORY STRUCTURE

### 8\. Root directory

```text
rust/crates/platform/access-control/
├── AGENTS.md
├── README.md
├── ACCESS-CONTROL-DESIGN.md
├── ACCESS-CONTROL-CONTRACT.md
├── CHANGELOG.md
│
├── rbac/
├── abac/
├── authorization/
│
├── catalog/
│   ├── resources/
│   ├── actions/
│   ├── permissions/
│   ├── role_definitions/
│   ├── attribute_definitions/
│   └── migrations/
│
├── conformance/
│   ├── rbac/
│   ├── abac/
│   ├── composition/
│   └── integration/
│
└── docs/
    ├── architecture/
    ├── contracts/
    ├── integration/
    ├── migration/
    └── verification/
```

The `authorization/` crate is conditional. It must not be registered until reconciliation proves that its proposed responsibilities are not already owned by security or application.

The access-control directory should remain a crate family rather than becoming an additional competing parent crate.

### PART III — ROLE-BASED ACCESS CONTROL

### 9\. Expanded RBAC crate

```text
rbac/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── RBAC-DESIGN.md
├── RBAC-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── assignment.rs
│   ├── permission.rs
│   ├── role.rs
│   ├── store.rs
│   ├── tests.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── registry/
│   ├── roles/
│   ├── permissions/
│   ├── assignments/
│   ├── hierarchy/
│   ├── inheritance/
│   ├── scopes/
│   ├── temporal/
│   ├── constraints/
│   ├── resolution/
│   ├── effective_permissions/
│   ├── administration/
│   ├── revisions/
│   ├── validation/
│   ├── compatibility/
│   ├── diagnostics/
│   └── errors/
│
├── tests/
├── benches/
├── fixtures/
└── docs/
```

Existing source files shall remain compatibility facades where their implementations are decomposed into nested modules.

No existing public interface shall be removed without an approved compatibility migration.

### 10\. RBAC foundation

```text
rbac/src/foundation/
├── mod.rs
├── role_id.rs
├── assignment_id.rs
├── permission_reference.rs
├── subject_reference.rs
├── scope_reference.rs
├── role_revision.rs
├── assignment_revision.rs
├── validity.rs
└── invariants.rs
```

| File                    | Responsibility                       |
| ----------------------- | ------------------------------------ |
| role_id.rs              | Role identity semantics              |
| assignment_id.rs        | Assignment identity semantics        |
| permission_reference.rs | Reference to registered permissions  |
| subject_reference.rs    | Reference to authoritative identity  |
| scope_reference.rs      | Organisation, Book or resource scope |
| role_revision.rs        | Versioned role configuration         |
| assignment_revision.rs  | Assignment revision tracking         |
| validity.rs             | Assignment validity intervals        |
| invariants.rs           | Fundamental RBAC invariants          |

Shared identity primitives must be reused from existing authoritative components.

### 11\. Role management

```text
rbac/src/roles/
├── mod.rs
├── definition.rs
├── descriptor.rs
├── catalogue.rs
├── creation.rs
├── modification.rs
├── retirement.rs
├── activation.rs
├── built_in.rs
├── custom.rs
├── cloning.rs
├── validation.rs
└── compatibility.rs
```

Roles shall support configurable names, descriptions, permissions, explicit denials, inheritance relationships, applicable scopes, lifecycle state and revisions.

Role definitions must be data-driven.

Vimbai shall not hardcode an exhaustive list of business roles.

### 12\. Permission management

```text
rbac/src/permissions/
├── mod.rs
├── definition.rs
├── parser.rs
├── canonicalization.rs
├── pattern.rs
├── wildcard.rs
├── grants.rs
├── denies.rs
├── matching.rs
├── normalization.rs
├── validation.rs
└── compatibility.rs
```

The existing `resource:action` syntax should remain supported.

Examples of proposed permission identifiers:

```text
books:read
books:export
books:restore
documents:read
documents:create
documents:issue
documents:export
invoices:create
invoices:approve
journal:post
journal:reverse
reports:read
payroll:read
payroll:approve
roles:assign
roles:revoke
```

These identifiers are illustrative. Existing published permission names must be inventoried before introducing new canonical names.

Wildcard permissions shall be explicitly governed. Introducing a new sensitive action must not accidentally expand historical wildcard grants without an approved compatibility policy.

### 13\. Role assignments

```text
rbac/src/assignments/
├── mod.rs
├── definition.rs
├── creation.rs
├── modification.rs
├── revocation.rs
├── activation.rs
├── expiration.rs
├── lookup.rs
├── uniqueness.rs
├── scope_validation.rs
├── history.rs
└── compatibility.rs
```

An assignment shall reference an authoritative subject, role, scope, validity interval and assignment authority.

The implementation must prevent:

* Cross-tenant role assignment.

* Unauthorised role assignment.

* Accidental identifier replacement.

* Invalid validity intervals.

* Assignment to retired roles.

* Unintended duplicate active assignments.

Security-related revocation, session invalidation and protective restrictions shall remain with their existing authoritative components.

### 14\. Role hierarchy

```text
rbac/src/hierarchy/
├── mod.rs
├── graph.rs
├── nodes.rs
├── edges.rs
├── ancestors.rs
├── descendants.rs
├── traversal.rs
├── cycle_detection.rs
├── scope_validation.rs
├── mutation.rs
└── consistency.rs
```

Role hierarchies shall support multiple inheritance where authorised.

Every insertion, replacement, import and hierarchy mutation must validate the complete affected graph.

Illustrative hierarchy. Actual inheritance direction and grants are explicit configuration, not implied by job titles.

### 15\. Permission inheritance

```text
rbac/src/inheritance/
├── mod.rs
├── direct.rs
├── transitive.rs
├── resolution.rs
├── grant_propagation.rs
├── deny_propagation.rs
├── provenance.rs
├── conflict_resolution.rs
└── validation.rs
```

Inherited permissions must retain their provenance.

Explicit denials shall take precedence within the applicable permission-resolution model.

A role must never inherit permissions across an unauthorised organisational boundary.

### 16\. Scoped roles

```text
rbac/src/scopes/
├── mod.rs
├── organisation.rs
├── book.rs
├── capability.rs
├── resource.rs
├── record.rs
├── field.rs
├── matching.rs
├── containment.rs
└── validation.rs
```

Scope definitions shall reference authoritative organisation, Book and resource identities.

The RBAC crate must not independently determine organisation membership.

### 17\. Temporal roles

```text
rbac/src/temporal/
├── mod.rs
├── validity_interval.rs
├── activation_time.rs
├── expiration_time.rs
├── evaluation_time.rs
├── scheduled_assignment.rs
├── historical_assignment.rs
└── validation.rs
```

Time-dependent permission evaluation shall use explicitly supplied authoritative time.

RBAC must not introduce its own global clock or duplicate security session management.

### 18\. Role constraints

```text
rbac/src/constraints/
├── mod.rs
├── assignment_constraints.rs
├── hierarchy_constraints.rs
├── scope_constraints.rs
├── mutually_exclusive_roles.rs
├── cardinality.rs
├── prerequisites.rs
└── validation.rs
```

These modules concern structural RBAC constraints only.

Security-related segregation of duties, transaction approvals and delegation must reuse existing security and workflow functionality.

### 19\. Effective permissions

```text
rbac/src/effective_permissions/
├── mod.rs
├── direct_permissions.rs
├── inherited_permissions.rs
├── explicit_denials.rs
├── applicable_assignments.rs
├── scope_resolution.rs
├── permission_origin.rs
├── explanation.rs
└── result.rs
```

Effective permission resolution shall explain why a permission exists, which role contributed it, which inheritance path applies and whether an explicit denial prevents it.

These explanations are inputs to the existing security evidence system, not a separate security audit infrastructure.

### 20\. RBAC resolution

```text
rbac/src/resolution/
├── mod.rs
├── request.rs
├── context.rs
├── candidate_roles.rs
├── applicable_assignments.rs
├── hierarchy_resolution.rs
├── permission_matching.rs
├── deny_resolution.rs
├── decision.rs
└── explanation.rs
```

The existing `RbacStore` shall remain the compatibility facade for authoritative RBAC operations.

### PART IV — ATTRIBUTE-BASED ACCESS CONTROL

### 21\. Expanded ABAC crate

```text
abac/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── ABAC-DESIGN.md
├── ABAC-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── decision.rs
│   ├── operator.rs
│   ├── rule.rs
│   ├── store.rs
│   ├── tests.rs
│   │
│   ├── foundation/
│   ├── contracts/
│   ├── attributes/
│   ├── attribute_types/
│   ├── attribute_schema/
│   ├── operators/
│   ├── expressions/
│   ├── conditions/
│   ├── rules/
│   ├── policy_sets/
│   ├── applicability/
│   ├── evaluation/
│   ├── decisions/
│   ├── obligations/
│   ├── revisions/
│   ├── validation/
│   ├── compatibility/
│   ├── diagnostics/
│   └── errors/
│
├── tests/
├── benches/
├── fixtures/
└── docs/
```

### 22\. ABAC foundation

```text
abac/src/foundation/
├── mod.rs
├── attribute_id.rs
├── rule_id.rs
├── policy_reference.rs
├── rule_revision.rs
├── evaluation_reference.rs
├── value_reference.rs
└── invariants.rs
```

These types shall represent ABAC-specific semantics while reusing existing common and security contracts.

### 23\. Attribute infrastructure

```text
abac/src/attributes/
├── mod.rs
├── definition.rs
├── namespace.rs
├── registry.rs
├── lookup.rs
├── subject_attributes.rs
├── resource_attributes.rs
├── action_attributes.rs
├── environment_attributes.rs
├── organisation_attributes.rs
├── book_attributes.rs
├── value_resolution.rs
└── validation.rs
```

### Attribute categories

| Category      | Examples                                               |
| ------------- | ------------------------------------------------------ |
| Subject       | Department, assigned function, employment relationship |
| Resource      | Owner reference, document type, record status          |
| Action        | Read, create, approve, export                          |
| Organisation  | Organisation reference, organisational unit            |
| Book          | Book reference, Book type, enabled capability          |
| Financial     | Exact amount, currency, transaction category           |
| Environmental | Authoritative time and operating context               |

Security-sensitive attributes such as device trust, authentication assurance and risk classification shall originate from the existing security infrastructure.

Client-supplied claims must not automatically become trusted attributes.

### 24\. Attribute types

```text
abac/src/attribute_types/
├── mod.rs
├── boolean.rs
├── text.rs
├── integer.rs
├── decimal.rs
├── monetary.rs
├── currency.rs
├── date.rs
├── timestamp.rs
├── duration.rs
├── identifier.rs
├── enumeration.rs
├── collection.rs
├── optional.rs
└── conversion.rs
```

Monetary comparisons must use Vimbai's authoritative exact monetary representation.

The ABAC crate must not introduce another money type, independent exchange-rate calculation or floating-point financial comparison.

Cross-currency comparisons require an explicitly authorised conversion context supplied by the responsible financial component.

### 25\. Attribute schemas

```text
abac/src/attribute_schema/
├── mod.rs
├── schema.rs
├── required_attributes.rs
├── optional_attributes.rs
├── type_constraints.rs
├── source_requirements.rs
├── compatibility.rs
└── validation.rs
```

Each registered attribute shall define its type, meaning, authorised source and applicability.

Security evidence provenance and freshness verification shall use the existing security contract.

### 26\. Operators

The current source already declares operators for equality, inequality, ordered comparisons, containment, prefix and suffix matching, membership, ranges and existence.

These should be preserved.

```text
abac/src/operators/
├── mod.rs
├── registry.rs
├── parsing.rs
├── dispatch.rs
│
├── comparison/
│   ├── mod.rs
│   ├── equality.rs
│   ├── inequality.rs
│   ├── ordering.rs
│   └── range.rs
│
├── textual/
│   ├── mod.rs
│   ├── contains.rs
│   ├── prefix.rs
│   └── suffix.rs
│
├── collections/
│   ├── mod.rs
│   ├── membership.rs
│   ├── intersection.rs
│   ├── subset.rs
│   └── quantification.rs
│
├── temporal/
│   ├── mod.rs
│   ├── before.rs
│   ├── after.rs
│   └── interval.rs
│
├── existence/
│   ├── mod.rs
│   ├── exists.rs
│   └── missing.rs
│
└── validation/
    ├── mod.rs
    ├── operand_types.rs
    └── compatibility.rs
```

New operators must have formally defined semantics and deterministic evaluation.

Unbounded executable scripts must not be accepted as ordinary ABAC conditions.

### 27\. Expressions

```text
abac/src/expressions/
├── mod.rs
├── expression.rs
├── literal.rs
├── attribute_reference.rs
├── comparison.rs
├── conjunction.rs
├── disjunction.rs
├── negation.rs
├── quantifier.rs
├── parser.rs
├── normalization.rs
├── type_checking.rs
└── validation.rs
```

The current single-condition rule model may be extended to support structured expressions.

For example:

```text
subject.department == resource.department
AND
action == "approve"
AND
resource.amount <= subject.approval_limit
```

This expression represents permission conditions. It does not replace the security crate's transaction-security policies.

### 28\. Conditions

```text
abac/src/conditions/
├── mod.rs
├── condition.rs
├── evaluation.rs
├── matched.rs
├── not_matched.rs
├── missing_attribute.rs
├── type_mismatch.rs
├── invalid_evidence.rs
└── indeterminate.rs
```

The evaluation model shall distinguish:

| Outcome       | Meaning                                |
| ------------- | -------------------------------------- |
| Matched       | Condition is satisfied                 |
| Not matched   | Condition is not satisfied             |
| Missing       | Required attribute is unavailable      |
| Type mismatch | Attribute cannot be compared correctly |
| Indeterminate | Reliable evaluation is impossible      |

A missing attribute in a mandatory deny condition must not be silently treated as proof that access is safe.

### 29\. Rules

```text
abac/src/rules/
├── mod.rs
├── definition.rs
├── descriptor.rs
├── effect.rs
├── priority.rs
├── action_scope.rs
├── resource_scope.rs
├── creation.rs
├── modification.rs
├── activation.rs
├── retirement.rs
├── validation.rs
└── compatibility.rs
```

Existing rule effects shall remain supported:

```text
allow
deny
warn
require_approval
```

Warnings and approval requirements shall be passed to existing authoritative obligation and workflow mechanisms.

The ABAC crate shall not independently execute approvals.

### 30\. Permission policy sets

```text
abac/src/policy_sets/
├── mod.rs
├── definition.rs
├── registry.rs
├── grouping.rs
├── applicability.rs
├── ordering.rs
├── revisions.rs
├── activation.rs
└── validation.rs
```

These are ABAC permission rule sets, not an alternative security-policy repository.

### 31\. ABAC evaluation

```text
abac/src/evaluation/
├── mod.rs
├── request.rs
├── context.rs
├── applicable_rules.rs
├── attribute_resolution.rs
├── expression_evaluation.rs
├── condition_evaluation.rs
├── effect_resolution.rs
├── deny_overrides.rs
├── obligation_references.rs
├── explanation.rs
└── result.rs
```

The existing `AbacStore` and `evaluate` interfaces shall remain compatible until approved migration is complete.

### 32\. ABAC decisions

```text
abac/src/decisions/
├── mod.rs
├── decision.rs
├── rule_outcome.rs
├── reason.rs
├── effect.rs
├── applicability.rs
├── obligation_reference.rs
└── compatibility.rs
```

The existing JSON decision fields must be preserved where required by published contracts.

```text
evaluations
triggered_count
blocked
allowed
effect
obligations
decided_by
```

A legacy `allowed: true` result carrying an unsatisfied mandatory approval obligation must not be interpreted as unconditional permission to execute.

### PART V — UNIFIED PERMISSION COMPOSITION

### 33\. Conditional authorisation crate

```text
authorization/
├── AGENTS.md
├── Cargo.toml
├── README.md
├── AUTHORIZATION-DESIGN.md
├── AUTHORIZATION-CONTRACT.md
│
├── src/
│   ├── lib.rs
│   ├── foundation/
│   ├── contracts/
│   ├── subjects/
│   ├── resources/
│   ├── actions/
│   ├── scopes/
│   ├── permissions/
│   ├── relationships/
│   ├── composition/
│   ├── decisions/
│   ├── effective_access/
│   ├── simulation/
│   ├── compatibility/
│   ├── diagnostics/
│   └── errors/
│
├── tests/
├── benches/
├── fixtures/
└── docs/
```

This crate is intentionally narrower than the earlier proposed authorisation architecture.

It excludes independent security enforcement, cryptography, delegation infrastructure, security evidence storage, risk assessment, emergency access, offline security and approval execution.

If the existing security contract already owns permission composition, this crate must not be introduced.

### 34\. Subject references

```text
authorization/src/subjects/
├── mod.rs
├── subject_reference.rs
├── subject_kind.rs
├── user_reference.rs
├── service_reference.rs
├── device_reference.rs
├── automation_reference.rs
└── resolution.rs
```

These modules shall reference authenticated identities.

They must not authenticate actors, issue credentials or independently determine identity trust.

### 35\. Resource registry

```text
authorization/src/resources/
├── mod.rs
├── resource_id.rs
├── resource_type.rs
├── descriptor.rs
├── namespace.rs
├── registry.rs
├── hierarchy.rs
├── ownership_reference.rs
├── scope_reference.rs
├── resolution.rs
└── validation.rs
```

Resources shall be registered dynamically by their authoritative components.

Examples include Books, organisations, documents, transactions, accounts, reports, payroll records, budgets, assets, inventory records and configuration objects.

### 36\. Action registry

```text
authorization/src/actions/
├── mod.rs
├── action_id.rs
├── descriptor.rs
├── namespace.rs
├── registry.rs
├── applicability.rs
├── compatibility.rs
└── validation.rs
```

Actions shall be extensible.

Adding a new domain operation must not require changing the underlying RBAC or ABAC evaluator.

### 37\. Permission registry

```text
authorization/src/permissions/
├── mod.rs
├── descriptor.rs
├── registry.rs
├── resource_action.rs
├── applicability.rs
├── aliases.rs
├── deprecation.rs
├── compatibility.rs
└── validation.rs
```

The permission registry shall not become a second manually maintained service catalogue.

Resource and action registration should be derived from or reconciled with existing authoritative contracts and operation definitions.

### 38\. Scope resolution

```text
authorization/src/scopes/
├── mod.rs
├── descriptor.rs
├── organisation_scope.rs
├── book_scope.rs
├── resource_scope.rs
├── record_scope.rs
├── field_scope.rs
├── containment.rs
├── intersection.rs
└── validation.rs
```

Scope resolution shall determine where an existing permission applies.

Tenancy remains responsible for establishing the actual organisational boundary.

### 39\. Relationship-based permission resolution

```text
authorization/src/relationships/
├── mod.rs
├── relationship_reference.rs
├── relationship_type.rs
├── provider_contract.rs
├── subject_resource.rs
├── resource_resource.rs
├── relationship_resolution.rs
├── applicability.rs
└── validation.rs
```

Relationship-based access control may support conditions such as:

* A household member accessing authorised shared records.

* A project participant accessing assigned project documents.

* An accountant accessing an assigned Book.

* An auditor accessing records within an authorised engagement.

The underlying relationships must come from authoritative components.

This module must not maintain a competing organisation, Book membership or business relationship database.

### 40\. Permission composition

```text
authorization/src/composition/
├── mod.rs
├── request.rs
├── context_reference.rs
├── rbac_result.rs
├── abac_result.rs
├── relationship_result.rs
├── applicability.rs
├── composition_profile.rs
├── deny_precedence.rs
├── indeterminate.rs
├── obligation_references.rs
├── explanation.rs
└── result.rs
```

The composition engine shall combine permission-model results according to explicitly defined applicability and precedence rules.

It must distinguish between a model that does not apply and a model that was required but failed to provide sufficient authority.

A required model's explicit denial must not be overridden by another model's permission grant.

### 41\. Decision model

| Decision       | Meaning                                            |
| -------------- | -------------------------------------------------- |
| Permit         | Required permission models authorise the action    |
| Deny           | An applicable permission rule prohibits the action |
| Conditional    | Permission requires an outstanding obligation      |
| Indeterminate  | Reliable permission resolution is impossible       |
| Not applicable | The evaluated model does not apply                 |

These are permission decisions.

The final protected-operation decision shall use the existing security contract and application orchestration.

Access-control must not introduce a competing final security decision model.

### 42\. Interactive decision example

### Authorisation decision simulator

Illustrative composition of independent authoritative decisions.

Identity authenticated

Tenancy boundary satisfied

RBAC decision

Permit

Deny

Unknown

ABAC decision

Permit

Deny

Unknown

Existing security engine

Permit

Deny

Step-up authentication required

Indeterminate

All required approvals satisfied

Final illustrative result

### Permit

The simulator assumes both RBAC and ABAC are mandatory for the illustrated operation. Actual applicability must follow authoritative configuration.

### 43\. Effective access

```text
authorization/src/effective_access/
├── mod.rs
├── request.rs
├── subject_access.rs
├── resource_access.rs
├── action_access.rs
├── scoped_access.rs
├── explanation.rs
└── result.rs
```

Effective access shall support administrative inspection and user-interface capability visibility.

A UI displaying an available operation is not proof that the operation remains authorised when executed.

Every protected operation must receive an authoritative enforcement decision.

### 44\. Permission simulation

```text
authorization/src/simulation/
├── mod.rs
├── scenario.rs
├── hypothetical_assignment.rs
├── hypothetical_rule.rs
├── comparison.rs
├── access_difference.rs
├── explanation.rs
└── result.rs
```

Administrators should be able to evaluate proposed role and permission changes before activation.

Simulation shall never modify authoritative permissions or execute protected operations.

### PART VI — SUPPORTED ACCESS CONTROL MODELS

### 45\. Unified model coverage

| Model                   | Implementation direction                                                   |
| ----------------------- | -------------------------------------------------------------------------- |
| RBAC                    | Existing RBAC crate                                                        |
| Hierarchical RBAC       | RBAC inheritance                                                           |
| Scoped RBAC             | RBAC scope resolution                                                      |
| Temporal RBAC           | RBAC assignment validity                                                   |
| ABAC                    | Existing ABAC crate                                                        |
| ReBAC                   | Authoritative relationship references                                      |
| Rule-based access       | ABAC expressions                                                           |
| Policy-based access     | Existing policy composition and security contracts                         |
| Capability-based access | Permission references; credential issuance remains authoritative elsewhere |
| Discretionary access    | Configurable authorised permission administration                          |
| Mandatory access        | Existing security classification and policies                              |
| Task-based access       | Workflow evidence consumed through ABAC                                    |
| Risk-adaptive access    | Existing security engine                                                   |
| Context-aware access    | ABAC with authoritative context                                            |
| Delegated access        | Existing delegation infrastructure                                         |

There shall not be a separate independent engine for every named access-control model.

### PART VII — BOOK-SPECIFIC ACCESS CONTROL

### 46\. Universal Book integration

Personal

Household

Community

Company

Government

Custom

Universal permission model

Subjects · Resources · Actions · Roles · Attributes · Scopes

Book definitions shall reference applicable permission resources and capabilities.

They shall not contain independent access-control implementations.

### 47\. Illustrative Book roles

| Book type   | Configurable example roles                      |
| ----------- | ----------------------------------------------- |
| Personal    | Owner, authorised adviser                       |
| Household   | Owner, member, dependent                        |
| Community   | Chairperson, secretary, treasurer, member       |
| Sole trader | Proprietor, accountant, employee                |
| Partnership | Partner, managing partner                       |
| Company     | Director, manager, accountant, employee         |
| Cooperative | Member, committee member, treasurer             |
| Non-profit  | Trustee, programme officer, finance officer     |
| Foundation  | Trustee, administrator                          |
| Trust       | Trustee, authorised beneficiary                 |
| Government  | Accounting officer, authorised officer, auditor |
| Custom      | User-defined roles                              |

These roles must not be hardcoded into the evaluation engine.

### 48\. Granular permission hierarchy

```text
Organisation
└── Book
    └── Capability
        └── Resource
            └── Record
                └── Field
                    └── Action
```

Permission scopes shall support organisation-wide, Book-specific, department-specific, project-specific, resource-specific, record-specific and field-specific access where applicable.

### 49\. Encrypted Book file permissions

The proposed Vimbai file family shall integrate with access-control.

| Format     | Relevant permission operations              |
| ---------- | ------------------------------------------- |
| .vbook     | Open, export, import, restore, share        |
| .vbooks    | Create collection, inspect, extract, export |
| .vbackup   | Create, inspect, restore, dispose           |
| .vdelta    | Export changes, import changes              |
| .vdoc      | Export, import, share document              |
| .vtemplate | Create, publish, import template            |

The Books crate owns Book containers. The documents crate owns document payload semantics. Existing security components own cryptographic policies and key-access protection.

Access-control shall only resolve the applicable permissions.

Possession of an exported file and its decryption key cannot be revoked through application permissions alone.

### PART VIII — ALL DOCUMENT FAMILIES

### 50\. Universal document authorisation

The access-control infrastructure shall support all document categories discussed throughout this conversation.

| Document family          | Examples of protected resources                                  |
| ------------------------ | ---------------------------------------------------------------- |
| Sales and commercial     | Quotations, invoices, credit notes, receipts, sales orders       |
| Procurement              | Requisitions, purchase orders, tenders, supplier invoices        |
| Accounting               | Journals, vouchers, ledgers, trial balances, statements          |
| Inventory                | Stock transfers, warehouse records, stock counts                 |
| Human resources          | Employment contracts, payroll records, payslips                  |
| Legal                    | Agreements, NDAs, leases, guarantees, legal notices              |
| Governance               | Constitutions, resolutions, minutes, ownership registers         |
| Taxation                 | Tax returns, assessments, certificates                           |
| Banking and treasury     | Statements, remittance records, financing documents              |
| Assets                   | Asset registers, valuations, depreciation records, title deeds   |
| Budgeting                | Budgets, forecasts, variance reports, business plans             |
| Manufacturing            | Work orders, cost sheets, production records                     |
| Logistics                | Shipping records, customs documents, delivery evidence           |
| Insurance and actuarial  | Policies, claims, valuations, solvency reports                   |
| Audit and compliance     | Audit evidence, risk registers, compliance reports               |
| Projects                 | Charters, schedules, progress reports, change requests           |
| Government               | Appropriations, warrants, public budgets, accountability reports |
| Non-profit and community | Membership, donations, grants, beneficiary records               |
| Personal and household   | Personal statements, household bills, inheritance records        |
| Administration           | Letters, memoranda, notices, policies, licences                  |

The document registry shall remain authoritative for the complete list of document types.

Access-control must not maintain a duplicate document catalogue.

### 51\. Document actions

Document permissions should distinguish creating, importing, scanning, viewing, editing drafts, reviewing, approving, issuing, signing, exporting, sharing, archiving, restoring and requesting disposal.

The actual document lifecycle remains with `platform/documents/`.

Security classification, redaction protection, cryptographic signature policies and legal restrictions must reuse their authoritative components.

### 52\. Field-level and record-level access

A payroll administrator might be permitted to read employee salary records while a departmental manager may see only approved aggregate payroll expenses.

A procurement officer may view supplier invoices but not confidential supplier banking details.

Field-level permission decisions must be applied before data is returned, indexed, exported or included in derived views where disclosure would violate the permission boundary.

Database query enforcement and document redaction remain with their respective authoritative components.

### PART IX — FINANCIAL AUTHORISATION

### 53\. Financial operations

| Operation          | Permission responsibility                 |
| ------------------ | ----------------------------------------- |
| Create transaction | Resolve creation permission               |
| Submit journal     | Resolve submission permission             |
| Approve journal    | Resolve approval permission               |
| Post journal       | Resolve posting permission                |
| Reverse journal    | Resolve reversal permission               |
| View ledger        | Resolve ledger-read permission            |
| Close period       | Resolve period administration permission  |
| Reopen period      | Resolve reopening permission              |
| Export statements  | Resolve reporting and export permissions  |
| Manage accounts    | Resolve account administration permission |
| Restore Book       | Resolve restoration permission            |

### 54\. Ledger-core non-duplication

Access-control must never implement:

* Double-entry balancing.

* Journal posting.

* Monetary arithmetic.

* Account balance calculation.

* Financial reversal logic.

* Ledger hash chains.

* Financial reconciliation.

* Accounting period correctness.

* Ledger recovery algorithms.

* Financial transaction persistence.

An actor may have permission to post a transaction while the transaction itself is financially invalid.

The authoritative ledger must still refuse that transaction.

Permission does not imply financial validity.

### PART X — ADMINISTRATION AND USER EXPERIENCE

### 55\. Role administration

### Roles and permissions

Company Book — illustrative administration interface

Finance administrator

Manages authorised finance operations

Accountant

Accounting and financial reporting

Bookkeeper

Transaction preparation

Auditor

Authorised read-only inspection

Custom role

Configurable permissions

### 56\. Permission configuration example

### Configure Bookkeeper role

Illustrative permission editor — changes are not applied to Vimbai.

View financial records

Create transactions

Approve transactions

Post journals

View payroll

Export Book

Manage roles

Restore backups

2 permissions selected

Reset

Actual administration interfaces must be implemented in the appropriate Vimbai application components.

Access-control provides definitions, resolution and validation, not a separate UI framework.

### PART XI — PERSISTENCE, OFFLINE OPERATION AND SCALABILITY

### 57\. Persistence contracts

```text
rbac/src/contracts/
├── mod.rs
├── role_repository.rs
├── assignment_repository.rs
├── permission_registry.rs
├── revision_provider.rs
└── transaction_context.rs

abac/src/contracts/
├── mod.rs
├── rule_repository.rs
├── attribute_provider.rs
├── schema_provider.rs
├── revision_provider.rs
└── transaction_context.rs
```

These interfaces shall reuse the existing database and application infrastructure.

They shall not introduce independent SQLite, PostgreSQL or other database implementations.

### 58\. Versioned configuration

Role definitions, assignments, ABAC rules and applicable permission configurations shall support versioned changes.

Concurrent updates must not silently overwrite another authorised administrator's changes.

Database concurrency mechanisms and existing security concurrency policies remain authoritative.

### 59\. Offline permission resolution

The existing offline-security implementation shall supply applicable trusted offline evidence.

RBAC and ABAC shall be capable of evaluating supported locally available permission configurations without requiring permanent connectivity.

Access-control shall not independently implement signed offline credentials, device trust, cryptographic verification or revocation synchronisation.

Remote revocation cannot be guaranteed immediately on a disconnected device.

### 60\. Scalability

The permission engines shall support deployment from a single offline Personal Book to large organisations with extensive role hierarchies and resource inventories.

Evaluation should use appropriate indexing, scoped candidate selection, bounded traversal, incremental configuration updates and reusable validated policy representations.

Caching infrastructure must reuse existing platform capabilities.

Cached permission results must be bound to relevant subject, scope, configuration revision and authoritative validity information.

No arbitrary fixed role count, permission count, organisation count or Book count shall define the architecture.

Operational resource budgets remain necessary to prevent resource exhaustion.

### PART XII — COMPATIBILITY AND MIGRATION

### 61\. Existing file migration plan

| Existing file      | Expansion direction                              |
| ------------------ | ------------------------------------------------ |
| rbac/assignment.rs | Compatibility facade for assignment modules      |
| rbac/permission.rs | Canonical permission parsing and matching facade |
| rbac/role.rs       | Role catalogue and hierarchy facade              |
| rbac/store.rs      | Existing public RBAC interface                   |
| rbac/tests.rs      | Preserve existing regression tests               |
| abac/decision.rs   | Existing decision interface                      |
| abac/operator.rs   | Operator dispatch and comparison facade          |
| abac/rule.rs       | Rule definition and management facade            |
| abac/store.rs      | Existing public ABAC interface                   |
| abac/tests.rs      | Preserve existing regression tests               |

### 62\. Compatibility directories

```text
rbac/src/compatibility/
├── mod.rs
├── legacy_roles.rs
├── legacy_assignments.rs
├── legacy_permissions.rs
├── legacy_decisions.rs
├── serialization.rs
└── migration.rs

abac/src/compatibility/
├── mod.rs
├── legacy_rules.rs
├── legacy_operators.rs
├── legacy_attributes.rs
├── legacy_effects.rs
├── legacy_decisions.rs
├── serialization.rs
└── migration.rs
```

Existing valid configurations must survive migration.

Configurations that violate mandatory tenant boundaries or contain invalid inheritance relationships must be identified and safely reconciled rather than silently accepted.

### PART XIII — TESTING AND VERIFICATION

### 63\. RBAC testing

```text
rbac/tests/
├── roles/
│   ├── creation.rs
│   ├── modification.rs
│   └── retirement.rs
├── assignments/
│   ├── uniqueness.rs
│   ├── expiry.rs
│   ├── revocation.rs
│   └── scope_validation.rs
├── permissions/
│   ├── parsing.rs
│   ├── wildcard.rs
│   ├── grants.rs
│   └── explicit_denies.rs
├── hierarchy/
│   ├── multiple_inheritance.rs
│   ├── cycle_detection.rs
│   └── cross_scope_inheritance.rs
├── resolution/
│   ├── effective_permissions.rs
│   ├── deny_precedence.rs
│   └── deterministic_results.rs
├── compatibility/
├── property/
└── scale/
```

### 64\. ABAC testing

```text
abac/tests/
├── attributes/
│   ├── types.rs
│   ├── missing.rs
│   └── schema_validation.rs
├── operators/
│   ├── equality.rs
│   ├── ordering.rs
│   ├── monetary.rs
│   ├── collections.rs
│   └── temporal.rs
├── expressions/
│   ├── conjunction.rs
│   ├── disjunction.rs
│   └── negation.rs
├── evaluation/
│   ├── applicability.rs
│   ├── deny_overrides.rs
│   ├── missing_evidence.rs
│   ├── type_mismatch.rs
│   └── obligations.rs
├── compatibility/
├── property/
├── fuzz/
└── scale/
```

### 65\. Cross-component conformance

```text
conformance/
├── rbac/
├── abac/
├── composition/
└── integration/
    ├── identity/
    ├── tenancy/
    ├── security/
    ├── books/
    ├── documents/
    ├── workflow/
    ├── ledger/
    ├── database/
    ├── api_server/
    ├── local_runtime/
    └── offline_sync/
```

Integration tests shall verify that access-control consumes existing security functionality rather than implementing alternative security mechanisms.

The existing financial-integrity test infrastructure must remain authoritative for ledger invariants.

### 66\. Benchmarks

```text
rbac/benches/
├── role_resolution.rs
├── hierarchy_traversal.rs
├── permission_matching.rs
├── assignment_lookup.rs
└── effective_permissions.rs

abac/benches/
├── attribute_resolution.rs
├── operator_evaluation.rs
├── expression_evaluation.rs
├── rule_selection.rs
└── decision_resolution.rs
```

Benchmark evidence shall include memory consumption, evaluation latency, configuration-update cost and scalability under representative workloads.

### PART XIV — DOCUMENTATION CONTRACTS

### 67\. Comprehensive documentation structure

```text
docs/
├── ARCHITECTURE.md
├── RESPONSIBILITY_BOUNDARIES.md
├── DEPENDENCY_GRAPH.md
├── RBAC_MODEL.md
├── ABAC_MODEL.md
├── PERMISSION_MODEL.md
├── ROLE_HIERARCHY.md
├── PERMISSION_INHERITANCE.md
├── SCOPE_MODEL.md
├── ATTRIBUTE_MODEL.md
├── EXPRESSION_MODEL.md
├── DECISION_COMPOSITION.md
├── BOOK_INTEGRATION.md
├── DOCUMENT_INTEGRATION.md
├── SECURITY_INTEGRATION.md
├── TENANCY_INTEGRATION.md
├── IDENTITY_INTEGRATION.md
├── LEDGER_INTEGRATION.md
├── WORKFLOW_INTEGRATION.md
├── DATABASE_INTEGRATION.md
├── OFFLINE_INTEGRATION.md
├── COMPATIBILITY.md
├── MIGRATION.md
├── PERFORMANCE.md
├── VERIFICATION.md
├── IMPLEMENTATION_PLAN.md
├── READINESS.md
└── components/
    ├── rbac/
    │   ├── roles/
    │   ├── permissions/
    │   ├── assignments/
    │   ├── hierarchy/
    │   └── resolution/
    ├── abac/
    │   ├── attributes/
    │   ├── operators/
    │   ├── expressions/
    │   ├── rules/
    │   └── evaluation/
    └── authorization/
        ├── resources/
        ├── actions/
        ├── scopes/
        └── composition/
```

Every implementation file shall have a corresponding design contract following applicable repository governance.

The contract shall describe purpose, ownership, dependencies, public interfaces, inputs, outputs, invariants, algorithms, failure behaviour, resource behaviour, integration requirements, verification and freeze criteria.

No placeholder implementation shall be represented as complete.

### PART XV — IMPLEMENTATION ROADMAP

### 68\. Dependency-first implementation sequence

| Phase | Required deliverable                                              |
| ----- | ----------------------------------------------------------------- |
| 1     | Complete inspection of existing RBAC and ABAC source              |
| 2     | Inspect local SECURITY_CONTRACT.md and implementation             |
| 3     | Reconcile all authoritative responsibility boundaries             |
| 4     | Inventory existing permissions, consumers and published contracts |
| 5     | Preserve existing behaviour through regression tests              |
| 6     | Strengthen role and assignment scope validation                   |
| 7     | Strengthen role hierarchy and inheritance correctness             |
| 8     | Establish canonical permission definitions                        |
| 9     | Introduce typed ABAC attributes                                   |
| 10    | Strengthen operator and expression correctness                    |
| 11    | Establish explicit missing-evidence semantics                     |
| 12    | Integrate existing security obligation mechanisms                 |
| 13    | Resolve whether an authorisation coordinator is necessary         |
| 14    | Integrate authoritative tenancy and identity evidence             |
| 15    | Integrate universal Book permissions                              |
| 16    | Integrate document permissions                                    |
| 17    | Integrate financial operation permissions                         |
| 18    | Verify API-server enforcement                                     |
| 19    | Verify local-runtime enforcement                                  |
| 20    | Verify synchronisation enforcement                                |
| 21    | Execute concurrency and scale verification                        |
| 22    | Complete migration and compatibility verification                 |
| 23    | Assess D4 design readiness                                        |
| 24    | Implement and verify production readiness                         |

### 69\. Acceptance criteria

### Access-control acceptance checklist

0/22

Existing RBAC and ABAC functionality preserved

SECURITY_CONTRACT.md fully reconciled

No duplicated security engine

No duplicated ledger-core functionality

No circular crate dependencies

Role inheritance is cycle-safe

Cross-tenant role assignments are rejected

Permission resolution is deterministic

Explicit denials have correct precedence

Expired assignments cannot grant access

ABAC uses authoritative typed attributes

Missing mandatory evidence cannot grant access

Monetary comparisons preserve exact precision

Mandatory obligations cannot be bypassed

New Book types require no engine rewrite

New document types require no engine rewrite

API-server enforcement verified

Local-runtime enforcement verified

Offline integration uses existing security infrastructure

Compatibility and migration tests pass

Scale and resource tests pass

All applicable repository governance requirements satisfied

These are proposed acceptance requirements, not verified implementation results.

### PART XVI — FINAL ARCHITECTURAL POSITION

### 70\. Final repository structure

```text
rust/crates/
├── common/
│
├── kernel/
│   ├── ledger-core/
│   └── ledger-services/
│
├── domains/
│   ├── security/
│   │   ├── SECURITY_CONTRACT.md
│   │   └── src/
│   │       └── Existing security implementation
│   ├── accounting/
│   ├── audit/
│   ├── workflow/
│   └── ...
│
├── application/
├── calculations/
├── adapters/
│
└── platform/
    ├── access-control/
    │   ├── rbac/
    │   ├── abac/
    │   └── authorization/   # Conditional proposal
    ├── books/
    ├── documents/
    ├── identity/
    ├── tenancy/
    ├── offline-sync/
    ├── events/
    ├── notifications/
    ├── integrations/
    ├── alerts/
    ├── webhooks/
    ├── admin/
    └── cache/
```

### 71\. Repository verification status

| Evidence                                    | Status                                   |
| ------------------------------------------- | ---------------------------------------- |
| Current inspected commit                    | Verified                                 |
| Existing access-control directory inventory | Verified                                 |
| RBAC package manifest                       | Fully read                               |
| ABAC package manifest                       | Fully read                               |
| RBAC public module declarations             | Previously inspected; matching blob      |
| ABAC public module declarations             | Previously inspected; matching blob      |
| RBAC permission implementation              | Previously fully read; matching blob     |
| RBAC assignment implementation              | Partially read                           |
| RBAC role implementation                    | Partially read                           |
| RBAC store implementation                   | Partially read                           |
| ABAC rule implementation                    | Partially read                           |
| ABAC operator implementation                | Partially read                           |
| ABAC decision implementation                | Previously partially read; matching blob |
| ABAC store implementation                   | Fully read                               |
| GitHub security lib.rs                      | Fully read                               |
| Local SECURITY_CONTRACT.md                  | Not accessible                           |
| Local expanded security implementation      | User-confirmed                           |
| Complete dependency reconciliation          | Pending                                  |
| Complete test inspection                    | Pending                                  |
| Tests executed                              | No                                       |
| Repository modified                         | No                                       |
| D4 certification                            | Pending                                  |

The principal blocker is access to your locally implemented security contract and source files. Without those files, I cannot honestly certify that every proposed access-control module is free from duplication.

The proposed `authorization/` crate is particularly subject to this reconciliation.

### 72\. Fundamental architectural principle

Identity

Who is acting?

Tenancy

Which organisational boundary applies?

Books

Which Book is involved?

RBAC

What permissions do the actor's roles grant?

ABAC

What permission conditions apply?

Security

What protective conditions must be satisfied?

Ledger-core

Is the financial operation valid?

Application

Can the complete operation proceed?

Vimbai shall have one authoritative implementation for each responsibility.

Access-control resolves permissions. Security protects operations. Ledger-core preserves financial correctness. Application coordinates them. No component duplicates another component's authority.


## TRUST design upgrade: implementation handoff

Preserve existing owners, compatibility obligations and published interfaces. Treat the evidence packet as additional design and test requirements; do not enable behavior from documentation alone.

See [repository adoption and verification](../../../../review/BATCH-118-REPOSITORY-ADOPTION.md). The existing design above is retained verbatim. These additions are proposed requirements, not runtime evidence or blanket supersession.

**Batch 093 implementation handoff reconciliation.** A shared human controller does not grant both scopes or inherit Company privileges. See [operation contracts](../../../../review/BATCH-093-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-093-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 086 implementation handoff reconciliation.** Check current proof for exact origin Book, action, actor and device-generation scope on admission and lookup. See [operation contracts](../../../../review/BATCH-086-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-086-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 076 implementation handoff reconciliation.** Separate data read, export creation, private release, artifact open and target import. Recheck revocation on new exposure. See [operation contracts](../../../../review/BATCH-076-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-076-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 075 implementation handoff reconciliation.** Scope origin, carrier, receiver and finance access independently; visible arrival or GPS status cannot authorize receipt or invoice. See [operation contracts](../../../../review/BATCH-075-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-075-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 071 implementation handoff reconciliation.** Owner, seller, shopper and reviewer access differ; peek or export requires scoped minimization and independently verified grants. See [operation contracts](../../../../review/BATCH-071-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-071-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 068 implementation handoff reconciliation.** Series setup, generation, issue, send and ledger paths require independent scoped grants and current evidence. See [operation contracts](../../../../review/BATCH-068-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-068-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 066 implementation handoff reconciliation.** Require independent member and group permissions for allowed fields; no shortcut via organization membership or holder label. See [operation contracts](../../../../review/BATCH-066-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-066-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 065 implementation handoff reconciliation.** Donor self-view, fund governance, receipt attribution, financial posting and export are independently scoped grants. See [operation contracts](../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 062 implementation handoff reconciliation.** Scope original, derivative, OCR text, draft edit and expense approval separately; aggregate counts must not disclose other Books. See [operation contracts](../../../../review/BATCH-062-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-062-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 061 implementation handoff reconciliation.** Separate permission to review, close, amend, issue or view; a Book role or offline permission snapshot grants no implicit reopen. See [operation contracts](../../../../review/BATCH-061-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-061-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 060 implementation handoff reconciliation.** Membership and scoped grants stay independently authoritative; no incremental authorization from plan tier, provider status or local lease alone. See [operation contracts](../../../../review/BATCH-060-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-060-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 058 implementation handoff reconciliation.** Employee self-read, employer approval, reconciliation and sensitive export are separately scoped grants rechecked on access. See [operation contracts](../../../../review/BATCH-058-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-058-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 057 implementation handoff reconciliation.** Grant scope separates observing, approving rates, applying, exporting and accounting decisions. See [operation contracts](../../../../review/BATCH-057-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-057-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 056 implementation handoff reconciliation.** Recheck current scoped authority on admission; offline roles and previously issued decisions are not durable budget capacity. See [operation contracts](../../../../review/BATCH-056-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-056-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Batch 044 implementation handoff reconciliation.** An eligible current signed receipt establishes an owning outcome, not that every actor may view it. Recheck exact action scope and field release separately from qualified device/adoption state. See [operation contracts](../../../../review/BATCH-044-OPERATION-INDEX.md) and [acceptance method](../../../../review/BATCH-044-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.


---

## Candidate 101: source-anchored implementation readiness

# Ownership

This file owns role and attribute grant evaluation.

# Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

# Invariants

Observed pinned source `rust/crates/platform/access-control/rbac/src/lib.rs:16` (`pub mod role;`): Existing role-access library declares role definitions independently from assignments and store modules.

Revision 74 source evidence: Pinned source rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md (blob 06f06ecde6dd5876c8ed156ad322125b439cf7aa): The pinned master scopes RBAC and ABAC separately and makes authorization composition conditional on existing Security authority.

Required behavior: Keep permission evidence, required obligations and final protective enforcement distinct. No competing authorization crate is designed in this batch.

Revision 45 source observation at 2187ba166dcc (blob 06f06ecde6dd5876c8ed156ad322125b439cf7aa): Compiled RBAC and ABAC are separate components.
Proposed protected behavior: Use grants, evaluated conditions and fulfilled obligations as independent authoritative facts, and report unresolved conditions without dispatch.

Reconciliation rule: Master design keeps role catalog metadata, attribute rules and supplied decisions distinct; a role descriptor is not independent proof of permission for a document.

# Integration

```text
verified scoped authority evidence
   ↓
role and attribute grant evaluation
   ↓
authorized effect and evidence owners
```

# Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

# Determinism

Pin immutable revisions and deterministic decision inputs.

# Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

# Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

# Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

# Testing

File-specific proposed acceptance (NotRun): Synthetic role R and recorded deny D reference the same document; administrative overview retains both and reports denial without equating role existence and access.

Proposed acceptance IDs TA04, TA05, TA08 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed. IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved. IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission. IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.


---

[Original pinned companion retained verbatim above.]

### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/access-control/ACCESS-CONTROL-DESIGN.md (blob 06f06ecde6dd5876c8ed156ad322125b439cf7aa): The pinned master scopes RBAC and ABAC separately and makes authorization composition conditional on existing Security authority.

Proposed: Keep permission evidence, required obligations and final protective enforcement distinct. No competing authorization crate is designed in this batch.

Acceptance: IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed. IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved. IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission. IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.

### Revision 74: Typed permission contributions and protective enforcement

RBAC owns scoped role and assignment evidence. ABAC owns typed conditions, effects and referenced obligations. Tenancy establishes the institutional boundary, Platform Identity supplies authenticated principal evidence, Domain Identity supplies economic identity evidence, and Security applies final protective decision. Use an expected-revision envelope binding principal, tenant, Book, resource, action, relevant role/rule revisions, authoritative evidence cut and exact operation. Cache age and permission metadata are never standing protection against a changed authority revision.

For qualified role evaluation, explicit applicable denies survive inheritance. Wildcard scope is pinned to approved catalog semantics; adding a sensitive action must not silently expand history. For attributes, preserve Present(false/zero), Absent, Null, Stale, Invalid, WrongType and UnknownSource distinctly. Money uses exact authorised values and independently qualified conversion. Unsupported required providers and budget exhaustion produce indeterminate outcomes, not a permit.

Keep legacy wire compatibility, including the existing ABAC allowed/blocked/effect and obligations fields. A result containing an outstanding approval is not executable permission even when compatibility allowed is true. Keep consent, protected membership, Security policy and final execution proof independently checked; do not instantiate a competing permission composer or a new authorization crate as part of this handoff.

---

## Reconciled contract: Attribute policy authority and obligations

> Merged unchanged from the former design overlay. It describes a design scope rather than one source file. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Attribute policy authority and obligations

### 14.1 Document identity

**Work package** Attribute policy authority and obligations · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/abac` · **Design path** `rust/crates/platform/access-control/abac/DESIGN.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `37cd43c7a604634cafbf207338a0cf0813d3358b` · **Review** Production modules and manifest reviewed. Test cases inventoried by name and relevant assertions sampled.

**Authority and responsible component** ABAC crate. Identity and tenancy supply verified context. Application enforcement owns the final grant.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own registered rules, deterministic condition evaluation and typed obligations. Apply risk restrictions and approval requirements while leaving membership, baseline privileges and ledger posting authority in their respective components.

### 14.3 Existing implementation

`AbacStore` has public rules and a configurable default effect. `evaluate` orders effects deny, approval, warning, allow, default, then sets `allowed` from `blocks`, which only detects Deny. Rule filtering uses organisation/resource strings; disabled rules are prefiltered. `RuleSet::update` validates an updated shape but can change organisation without scoped lookup. `operator.rs` uses `f64` for numeric comparisons and coercion, recursively visits arrays and defaults invalid string operands to empty strings for text predicates. Current test names include compatibility behavior for allowed warnings and approvals. The production API manifest has no direct ABAC dependency at this revision.

### 14.4 Architectural design

Compile scoped typed policies before activation. Bind each attribute to an authority and provenance policy: actor context from identity, scope from tenancy, resource facts from durable state, designated proposed values from validated commands, and environment facts from trusted deployment configuration. Return a strict restriction outcome plus obligations. Legacy response booleans remain a documented compatibility projection only.

### 14.5 Directory and file structure

`rule.rs` owns shape validation and versioned set membership. `operator.rs` owns typed operands/evaluation. `decision.rs` owns combining policy findings, reasons and obligations. `store.rs` manages immutable published revisions after integration. `lib.rs` owns the public surface and `tests.rs` owns crate verification.

### 14.6 File-level specifications

Propose `evaluate(snapshot, facts, budget) -> Result<Restriction, PolicyFailure>` with `Restriction::{Deny, Pass, PendingApproval}` and typed obligations/evidence. `Pass` carries warning evidence and applies only to an existing baseline grant. Missing required attributes, incompatible types and unknown operator versions become indeterminate. Match optional fields via schema-declared presence predicates. Fixed protocol operators have explicit input types and semantics.

### 14.7 Behavioural contracts

Evaluate in stable descending priority, canonical rule ID order. Any matching deny wins. Otherwise collect every matching approval requirement by rule ID/version and deduplicate identical snapshot-bound identifiers. A warning alone cannot convert no baseline grant into a grant. Verify approvals against actor, tenant, action, command digest, rule revision, approver eligibility, separation of duties, expiry and prior use, inside the authorized write fence.

### 14.8 Data contracts

Rule identity is scope plus rule ID, immutable across updates. Persist snapshot revision, schema version, attribute names/types and accepted operators. Monetary comparisons use exact decimal/currency semantics and an explicit conversion basis where policy permits. Specify collection quantifier per operator, including the distinction between absence, null, empty and invalid. Store trace reasons and provenance IDs with sensitive values redacted by policy.

### 14.9 Financial invariants

A price or amount near a policy threshold compares exactly across engines. Require matching currency or approved exact conversion inputs, including rate evidence. Approval applies to the exact operation and does not authorise financial posting on its own.

### 14.10 Error handling

Reject unknown schema paths, operand mismatches, stale revision, unverifiable identity/attribute evidence and work exhaustion before grant issuance. Keep diagnostic evidence in protected audit and return an appropriate denial or temporary-unavailable outcome with correlation reference.

### 14.11 Integration

The engine's authorization composition loads immutable snapshots and converts normalized policy inputs. Storage checks the relevant revisions at write and receipt disclosure. The wire facade never supplies privileged facts through arbitrary JSON. Profile scope and freshness rules apply identically to hosted and local callers.

### 14.12 Migration

Compile old rule shapes without activation. Inventory string coercions, approximate thresholds, unsupported effects and unknown attributes. Translate only verified compatible semantics and review any changed outcome. Compare old/proposed decisions on versioned anonymized fixtures and validate approvals before migration. Never treat an invalid legacy rule as disabled automatically.

### 14.13 Security and privacy

Policy mutation requires scoped authority and tamper-evident revision evidence. Untrusted payload cannot claim trusted attribute provenance. Limit information in explanations. Replay resistance comes from a digest-, expiry- and revision-bound approval consumed atomically. Apply offline delegations only if all required authority evidence is current under local policy.

### 14.14 Resource management

Admit typed collections within byte, element and work budgets. Compile indexes by scope/resource/action. Evaluate bounded inputs without unbounded recursion or repeated clones. Resource exhaustion fails closed. Operator arity and the range's two endpoints are protocol shape constraints, not capacity ceilings.

### 14.15 Implementation sequence

Agree attribute ownership and typing → implement operator compiler → revisioned rules → deterministic restriction combiner → integration with baseline checks and approval persistence → compare and qualify hosted/offline behavior.

### 14.16 Verification

Plan `approval_only_never_produces_a_grant`, `missing_required_fact_is_indeterminate`, `money_threshold_is_exact`, `rule_update_cannot_move_scope`, `approval_is_bound_to_command_revision_and_subject` and `evaluation_is_permutation_invariant`. Fuzz decoder/operator pairs and validate stable outputs on repeated inputs, deep legacy collections and incompatible values.

### 14.17 Acceptance criteria

D4 requires approved typed attribute registry and precedence, scope, workflows and migration. Acceptance requires identical authorized outcomes on hosted and local paths for the same scope/snapshot, plus commit-time refusal for outdated evidence.

### 14.18 Outstanding decisions

Select adoption policy per route, define the protected evaluator's value shapes, and obtain approval-workflow ownership. Existing tests target some legacy behavior and were inventoried. No runtime tests or freeze claimed.

---

## Reconciled contract: Role and permission authority

> Merged unchanged from the former design overlay. It describes a design scope rather than one source file. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.



## Role and permission authority

### 14.1 Document identity

**Work package** Role and permission authority · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac` · **Design path** `rust/crates/platform/access-control/rbac/DESIGN.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `3a6ed627b0b99c9f16b581811ecafc9681db24a5` · **Review** Production modules and manifest reviewed. Test cases inventoried by name and relevant assertions sampled.

**Authority and responsible component** RBAC crate. Tenancy selects the scope under ADR-010. Identity establishes the actor.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

### 14.2 Purpose and scope

Own the role catalogue, inheritance, scoped assignments and baseline permission explanation. Tenancy controls whether the actor may enter an organisation or Book. Durable authorization decisions and grant issuance are application composition responsibilities.

### 14.3 Existing implementation

The inspected production modules are `lib.rs`, `permission.rs`, `role.rs`, `assignment.rs`, and `store.rs`. The caller owns an in-memory `RbacStore`; role and assignment stores are public. The permission parser accepts any nonempty sides after the first colon. Role insertion can replace an ID and store parents without the cycle checks in `set_parents`. The latter resolves parents by ID, with no same-organisation requirement. Assignments check role existence and active duplicate triples, with no role-scope equality or unique assignment-ID guard. Lineage uses stack traversal. A leading deny marker is handled differently at validation and evaluation. API identity has its own stored role projection and the production API manifest has no direct RBAC dependency at this commit. Existing tests cover permissions, deny precedence, expiry and some cycles.

### 14.4 Architectural design

Compile an immutable scope-bound role snapshot before publishing it. Resolve the actor and scope through tenancy. Make role, assignment and inheritance mutations expected-revision operations. Use separate create and update semantics, same-scope relationships, typed identifiers and indexed lookups. Return explicit baseline Grant, Deny or NoGrant from verified policy data. Only the composed enforcement gate may issue a storage grant.

### 14.5 Directory and file structure

`permission.rs` owns parsing and pattern matching. `role.rs` owns catalogue and graph validity. `assignment.rs` owns assignment identity, actor audit and expiry. `store.rs` owns the in-memory facade and effective permission projection. `lib.rs` controls exports and `tests.rs` owns crate-level verification. Persist through the platform integration boundary and database contract.

### 14.6 File-level specifications

Proposed types include `RoleKey(scope, role_id)`, `AssignmentKey(scope, assignment_id)`, `RoleSnapshot(scope, revision, roles, assignments)` and `PermissionRequest`. Expose `evaluate(snapshot, subject, request, trusted_time, budget) -> Result<RoleDecision, RoleFailure>`. Keep permission and permission-pattern parsers distinct. Canonical grammar requires two nonempty registered identifiers, with a whole-segment wildcard allowed in patterns only. Import legacy deny markers into the explicit deny set through one compatibility decoder.

### 14.7 Behavioural contracts

Validate each add or replacement against the entire resulting scoped graph. Use a visited set and deterministic breadth-first traversal with stable parent key ordering for explanation. Explicit deny from any applicable active assignment or ancestor wins. Active validity is assignment start inclusive, expiry exclusive. Reject invalid clock, graph and missing references at snapshot load/use. Revoke by expected revision and publish security evidence atomically. Historical assignments remain auditable when live grants expire.

### 14.8 Data contracts

The deployment/organisation scope and standalone-Book policy scope are distinct. IDs and normalized uniqueness keys are scoped. Record actor, target principal, role, start, expiry or explicit unbounded metadata, revision and revocation event. Validate an assignment references a role in the identical scope. Carry snapshot revision and role evidence IDs with internal decisions.

### 14.9 Financial invariants

The crate has no ledger mutation. A posting capability requires precise action and scoped resource, then separate membership, ABAC, separation-of-duties, period and ledger checks. A compatibility permission listing is never the posting authority.

### 14.10 Error handling

Return malformed permission, missing reference, duplicate conflict, cyclic graph, stale revision, budget exceeded or indeterminate authority. At enforcement, indeterminate and NoGrant deny. Detailed role lineage is restricted to authorized audit/admin views.

### 14.11 Integration

Tenancy and current identity role projection remain migration inputs. Compare current and proposed decisions in an isolated evaluator and resolve differences before enabling enforcement. Re-evaluate authorization revisions within financial commit fencing. Runtime caches may hold immutable snapshots keyed by scope/revision with eviction and observable freshness.

### 14.12 Migration

Stage legacy role graph and assignments, normalize deny markers and reject malformed or cross-scope references. Do not copy roles from an arbitrary different organisation or silently replace colliding IDs. Compare permissions for valid fixtures, record any loss of legacy permissions for approval and roll back by policy generation with revocation continuity.

### 14.13 Security and privacy

Privileged updates require distinct permissions and audit. Prevent definition, membership and role-assignment abuse from granting a caller rights they may not delegate. Owner protection remains the tenancy authority. UI receives bounded explanations filtered by actor permission.

### 14.14 Resource management

Use indexed roles/assignments and linear graph validation in vertices plus edges. Bound evaluation by deployment work, graph load and response budgets with typed exhaustion. No fixed hierarchy depth. Preserve explicit expiry policy and assess legacy zero timestamp sentinel at import.

### 14.15 Implementation sequence

Tighten parsing and immutable policy vocabulary → validate graphs/assignments → implement revisioned evaluator → add persisted composition and shadow evaluation → enable route enforcement after policy reconciliation.

### 14.16 Verification

Plan `role_create_validates_inherited_graph`, `a_role_cannot_inherit_from_another_scope`, `assignment_id_collision_cannot_overwrite`, `revocation_advances_policy_revision`, `explanations_use_stable_shortest_path` and `deny_marker_canonicalizes_without_panic`. Property-test deny precedence, lineage in generated DAGs and expiration boundaries. Fuzz legacy import and permission parsing using safe bounded workers.

### 14.17 Acceptance criteria

D4 requires approved operation/permission registry, revisioned snapshot model, deployment scope policy and an agreed mapping from legacy roles. Acceptance requires complete negative-case isolation and shadow evidence for all migrated capabilities. Release requires direct and gateway enforcement parity with current revisions.

### 14.18 Outstanding decisions

Required decisions include legacy permission namespace mapping, grant delegation policy and migration for roles entering an organisation from a standalone Book. Existing RBAC tests were inventoried, and no execution is claimed. Security and resilience freezes require concurrent revocation and offline expiry evidence.
