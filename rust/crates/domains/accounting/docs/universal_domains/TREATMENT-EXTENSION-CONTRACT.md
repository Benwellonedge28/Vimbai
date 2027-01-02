# Treatment Extension Contract

## Normative design
Register versioned declarative treatments with applicability predicates, evidence requirements, policy precedence, calculation capability references, posting semantics and disclosure effects. Reject ambiguous matches, unauthorized packages and incompatible versions. Extensions cannot bypass authorization or ledger validation. Pin versions for replay; retire without deleting history.

## Verification
Map to existing contracts before adding interfaces. Require positive, negative, replay and dependency-boundary tests appropriate to this requirement. Record unresolved gaps in the ownership register.

Status: design proposal; implementation and repository verification pending.

## As built, 2027-01-02

Built in `src/universal/treatments.rs`, with its tests.
