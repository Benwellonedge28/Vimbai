# Universal Dimensions And Limits

## Normative design
Use extensible dimension identifiers and versioned hierarchy references from authoritative sources. Validate scope and prevent double counting across overlapping dimensions. Apply configurable resource budgets, pagination and backpressure through runtime; no arbitrary fixed business cardinality. Physical and security limits remain enforceable.

## Verification
Map to existing contracts before adding interfaces. Require positive, negative, replay and dependency-boundary tests appropriate to this requirement. Record unresolved gaps in the ownership register.

Status: design proposal; implementation and repository verification pending.

## As built, 2027-01-02

Built in `src/universal/dimensions.rs`, with its tests.
