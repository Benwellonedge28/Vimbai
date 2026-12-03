

# Role assignment lifecycle

## 14.1 Document identity

**Work package** Role assignment lifecycle · P2, P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/assignment.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/rbac/src/assignment.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `fab2852f21d405a2074fa8eca41b71dddda04173` · **Review** complete

**Authority and responsible component** RBAC assignment component. Tenancy, identity and authorization policy own actor and scope proof.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Own assignment key uniqueness, temporal validity, lookup and revocation evidence. Pair assignment validity with the same scoped role snapshot.

## 14.3 Existing implementation

`assign` checks known role and active duplicate tuple, then inserts by supplied ID. `is_active` depends on expiry and treats zero as unbounded. It does not check assigned-at. `revoke`, `prune_expired` and bulk revocation remove from the in-memory map. `can_delete_role` checks currently active assignments in the role's organisation.

## 14.4 Architectural design

Treat assignment changes as scoped revisioned commands. Publish a revoked tombstone/event and an updated policy revision atomically, retaining audit provenance for expired or revoked assignments.

## 14.5 Directory and file structure

Keep lifecycle checks in `assignment.rs`; role reference validation shares the same scoped policy snapshot as `role.rs`, and ordinary decision callers use `store.rs`.

## 14.6 File-level specifications

Propose `validate_assignment(command, roles, trusted_time) -> Result<ValidatedAssignment, AssignmentError>`. Creation receives a new ID and authoritative issuer, while replacement and revocation require expected revision. Query by scope, subject and requested policy revision.

## 14.7 Behavioural contracts

Active means trusted time at or after effective start, before optional expiry, and absent a recorded revocation. Require expiry later than start. Enforce same-scope user, role and delegation, unique assignment key and uniqueness of overlapping active subject/role records. A conflicting replay grants nothing.

## 14.8 Data contracts

Persist qualified role and subject keys, grantor, issued/effective times, expiry kind, status and audit revision. Preserve revocation tombstones and distinguish legacy zero from an explicitly approved unbounded grant.

## 14.9 Financial invariants

Assignment duration determines authorization eligibility only. Commit-time policy freshness remains required for financial mutation.

## 14.10 Error handling

Classify conflicting assignment key, stale revision, missing role, invalid time window, unverified grantor and expired evidence. Preserve existing assignments after failed changes and deny when snapshot loading is indeterminate.

## 14.11 Integration

Use the storage grant and common transaction patterns for authoritative changes. Identity owns stable subject identifiers. Tenancy selects scope and role policy owns which assignments can be delegated.

## 14.12 Migration

Import valid legacy assignments into typed scopes and inventory duplicate or role-mismatched rows. Preserve history and compare effective permissions before activation. Return a specific operator outcome for unreconcilable entries.

## 14.13 Security and privacy

Privilege elevation requires approval where policy mandates it, and trusted administration. Raw actor or clock fields supplied by a request never establish eligibility. Revocation watermarks fence offline evaluation.

## 14.14 Resource management

Use indexed activation and expiry queries plus configurable scan budgets. Bound historical retention by evidence policy and legal obligations while preserving audit references.

## 14.15 Implementation sequence

Pin scoped keys and expiry semantics → implement validation and changes → integrate revision publication → verify concurrent and offline evaluation.

## 14.16 Verification

Plan `assignment_key_cannot_replace_other_subject`, `assignment_role_scope_must_match`, `future_assignment_has_no_grant`, `expiry_is_exclusive`, and `concurrent_revocation_fences_authorization`.

## 14.17 Acceptance criteria

Acceptance requires revision consistency, explicit duplicate handling, and one definitive stored outcome from concurrent commands. D4 requires authorized legacy and offline migration policy.

## 14.18 Outstanding decisions

Determine which role classes may have unbounded grants and exact retention policy. No freeze or tests executed.
