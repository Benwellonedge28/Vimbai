

# RBAC evaluator and compatibility facade

## 14.1 Document identity

**Work package** RBAC evaluator and compatibility facade · P2 and P6

**Status and readiness** D2 candidate, proposed local design for review. Target D4.

**Source path** `rust/crates/platform/access-control/rbac/src/store.rs` · **Design path** `docs/design/components/rust/crates/platform/access-control/rbac/src/store.rs.md`

**Source revision** `0801fdb6807c99f985a6a8ace878cf9de42345c6` · **Git object** `6c7c2c5fa94c4ece14b425c0ff071dcfbf299076` · **Review** Complete pinned file reviewed. Callers and related tests checked for this contract.

**Authority and responsible component** RBAC platform. The crate design governs policy semantics. Tenancy, identity and application own verified scope, actor and final enforcement.

The accepted repository ADRs govern this supplement. Proposed interfaces and test names below describe future work.

## 14.2 Purpose and scope

Coordinate validated role and assignment evidence and produce baseline permission decisions with stable provenance.

## 14.3 Existing implementation

RbacStore owns public mutable catalogue and assignments. check returns malformed/no-assignment/explicit-denial/no-grant or grants from the first matching traversal. effective_permissions and health expose separate views. No production direct consumer outside this crate is declared in the lockfile.

## 14.4 Architectural design

Use one immutable policy snapshot per decision and keep compatibility JSON projection out of enforcement. Publish a new snapshot only after validated changes commit with authoritative scope and revision.

## 14.5 Directory and file structure

store.rs owns evaluator and projection. permission.rs owns syntax. role.rs owns a validated graph. assignment.rs owns active assignment criteria.

## 14.6 File-level specifications

Propose evaluate(snapshot, subject, permission, trusted_time, budget) returning Deny, NoGrant or Grant plus bounded stable evidence. Snapshot owns scope and revision. Query returns typed statuses. Existing check retains its legacy shape while mapped consumers migrate.

## 14.7 Behavioural contracts

Check exact snapshot scope, collect active assignments, resolve same-scope ancestry, return Deny if any applicable deny matches, else Grant on a match, else NoGrant. Declare explanation order by shortest depth then role ID. Receipts persist caller-facing grant effects only under independent API authorization.

## 14.8 Data contracts

Decision evidence contains policy revision, role/assignment keys and evaluation time. Do not serialize trust-bearing types from arbitrary JSON.

## 14.9 Financial invariants

Baseline grants are prerequisites only. Domain period and ledger rules and scoped receipt apply independently.

## 14.10 Error handling

Return Indeterminate for unavailable/corrupt inputs and keep authorization closed. Legacy string reasons are presentation only.

## 14.11 Integration

Identity permissions_for currently supplies a separate legacy projection. Preserve compatibility while preparing a mapping and validating with tenancy and API consumers. No database dependency required for pure evaluation.

## 14.12 Migration

Validate old assignments and role definitions in shadow. Inventory rights changes and have them reviewed before activation.

## 14.13 Security and privacy

Expose bounded explanations to scoped authorized callers. A token claim, deprecated user display result, or mutable catalogue does not supply live authority.

## 14.14 Resource management

Validate and charge graph traversal work. Keep immutable snapshots reusable with configured cache and eviction budgets.

## 14.15 Implementation sequence

Land strict parser → role/assignment snapshot → facade evaluator → approved mapping and API enforcement.

## 14.16 Verification

Plan explicit_deny_precedes_every_grant, explanation_tie_is_stable, corrupt_snapshot_is_indeterminate and legacy_json_retains_expected_shape.

## 14.17 Acceptance criteria

D4 requires a concrete snapshot interface, stable key types and approved adoption mapping. Evaluate and expose no usable grant for stale or ambiguous evidence.

## 14.18 Outstanding decisions

Role namespace and role-policy mapping await integration. No tests or freeze.
