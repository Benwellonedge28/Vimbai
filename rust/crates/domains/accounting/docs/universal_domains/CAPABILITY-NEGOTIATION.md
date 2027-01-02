# Capability Negotiation

## Normative design
Expose supported fact schema versions, treatment capabilities, consistency modes and evidence requirements through existing integration contracts. Negotiate compatible versions before execution; return explicit unsupported capability outcomes. Discovery does not grant authorization. No consumer allowlist.

## Verification
Map to existing contracts before adding interfaces. Require positive, negative, replay and dependency-boundary tests appropriate to this requirement. Record unresolved gaps in the ownership register.

Status: design proposal; implementation and repository verification pending.

## As built, 2027-01-02

Built in `src/universal/capabilities.rs`, with its tests.
