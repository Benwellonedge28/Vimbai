

# RBAC compatibility and protected-policy tests

## 14.1 Document identity

**Work package** RBAC compatibility and protected-policy tests · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/tests.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/rbac/src/tests.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `47df43c0262f7fff8d033583d5a99e2159878f7d` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** RBAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own deterministic unit fixtures for compatibility behavior and the separately approved protected policy interfaces.

## 14.3 Existing implementation

Legacy fixtures cover parsed permission, wildcard scope, role inheritance, denies, expiry, revocation and effective grants. Tests are source evidence and were reviewed here.

## 14.4 Architectural design

assignments_are_unique_per_person_org_and_role explicitly assigns an org-1 role in org-2. Preserve the assertion only for legacy fixtures, and require same-scope roles in protected policy. Test graphs inserted with parents as well as set_parents.

## 14.5 Directory and file structure

Keep evaluator-local tests here and add independent API/SQL integration coverage to their owning harnesses.

## 14.6 File-level specifications

Use std test functions and existing JSON fixtures for legacy. Construct typed strict fixtures via the same validated interface as the policy compiler.

## 14.7 Behavioural contracts

Repeat deterministic evaluation against a fixed trusted clock and explicit revision. Verify complete outcomes, including error, obligations and evidence, for both positive and negative cases.

## 14.8 Data contracts

Fixture scope IDs and policy inputs are synthetic and must preserve typed distinctions. Do not borrow real Book data or production keys.

## 14.9 Financial invariants

Test posting-adjacent values as exact typed inputs. Ledger correctness belongs to ledger suites.

## 14.10 Error handling

Verify typed errors on invalid state and unchanged snapshot after failed changes. Test harness reports assertion failure via normal Rust test.

## 14.11 Integration

The unit suite runs without a store, hosted service or identity provider. End-to-end policy refresh and revocation need the consumer/provider harness.

## 14.12 Migration

Keep old vectors named as compatibility tests while adding strict cases. Remove the compatibility corpus only when owners approve retirement.

## 14.13 Security and privacy

Test wrong-scope, unverified or stale evidence without publishing protected data. Retain deterministic redacted diagnostics.

## 14.14 Resource management

Use bounded generated fixture depth and work under test runner settings. Exact assertions do not depend on host clocks.

## 14.15 Implementation sequence

Land strict interface contract → add focused fixtures and property corpus → link real integration suites.

## 14.16 Verification

Plan strict_assignment_rejects_cross_scope_role, insertion_rejects_cycle_before_publication, active_assignment_expiry_is_exclusive. Include fixture variants for changed order and negative boundary cases.

## 14.17 Acceptance criteria

D4 requires finalized owning strict signatures. Acceptance requires both compatibility and strict suites to produce the declared outcomes.

## 14.18 Outstanding decisions

No runtime tests executed or design freeze. Integration readiness depends on policy and storage owners.
