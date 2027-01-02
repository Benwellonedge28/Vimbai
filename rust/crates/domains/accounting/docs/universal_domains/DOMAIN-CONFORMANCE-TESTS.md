# Domain Conformance Tests

## Normative design
Test all 20 profiles through one neutral contract. Add a synthetic producer unknown at engine build time; compare equivalent facts from different callers, denied scopes, duplicate deliveries, policy transitions, offline provisional results, missing dependencies and replay. Verify dependency graph and absence of industry dispatch. Record evidence per test; no production claim until executable tests pass.

## Verification
Map to existing contracts before adding interfaces. Require positive, negative, replay and dependency-boundary tests appropriate to this requirement. Record unresolved gaps in the ownership register.

Status: design proposal; implementation and repository verification pending.

## As built, 2027-01-02

Built in `src/universal/conformance_tests.rs`, with its tests.
