# Universal Domain Design

## Normative design
Accept arbitrary authorized producers through neutral fact contracts. Separate caller authorization from treatment selection. Use extensible semantic identifiers, not closed industry enums. Profiles are test fixtures, not runtime dispatch tables. Preserve all existing treatments and map them to the shared engine before migration.

## Verification
Map to existing contracts before adding interfaces. Require positive, negative, replay and dependency-boundary tests appropriate to this requirement. Record unresolved gaps in the ownership register.

Status: design proposal; implementation and repository verification pending.

## As built, 2027-01-02

Built in `src/universal/engine.rs`, with its tests.
