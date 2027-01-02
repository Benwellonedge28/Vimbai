# Dependency Gap Protocol

## Normative design
Record missing capability, authoritative owner, expected contract, affected treatments and acceptance evidence. Do not implement a local substitute for common, calculations, domain facts, runtime, security or ledger. Block affected treatment explicitly until dependency is available; unaffected treatments may proceed.

## Verification
Map to existing contracts before adding interfaces. Require positive, negative, replay and dependency-boundary tests appropriate to this requirement. Record unresolved gaps in the ownership register.

Status: design proposal; implementation and repository verification pending.

## As built, 2027-01-02

Built in `src/universal/gaps.rs`, with its tests.
