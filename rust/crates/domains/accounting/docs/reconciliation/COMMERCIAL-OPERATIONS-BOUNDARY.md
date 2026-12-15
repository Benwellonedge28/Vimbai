# Commercial Operations Boundary

Batch 016. Repository Benwellonedge28/Vimbai, pinned commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. First 2400 characters of each design inspected; proposed boundaries, not certified APIs.

## Catalogue
Source: `rust/crates/domains/catalogue/CATALOGUE-DESIGN.md`, blob `b7324fed1e8094b194d8bd37c134f6090620e28b`.

- Domain authority: Offering definitions.
- Accounting authority: Product and service treatment.
- Acceptance: Consume versioned offering references; never infer recognition from catalogue price alone.
- Migration: preserve existing public capabilities; verify full contracts and consumer parity before relocation.

## Transport
Source: `rust/crates/domains/transport/TRANSPORT-DESIGN.md`, blob `2fa01aa130572c9f6ff259171e87680e29e74063`.

- Domain authority: Journey and fleet operations.
- Accounting authority: Transport financial treatment.
- Acceptance: Consume fulfilment and cost evidence; duplicate journey events must not duplicate posting.
- Migration: preserve existing public capabilities; verify full contracts and consumer parity before relocation.

## Logistics
Source: `rust/crates/domains/logistics/LOGISTICS-DESIGN.md`, blob `05a83b31aa9815e329dd4942e877dbdf2506b795`.

- Domain authority: Shipment coordination.
- Accounting authority: Distribution financial treatment.
- Acceptance: Delivery evidence does not alone establish transfer of control; apply policy and contract evidence.
- Migration: preserve existing public capabilities; verify full contracts and consumer parity before relocation.

## Maintenance
Source: `rust/crates/domains/maintenance/MAINTENANCE-DESIGN.md`, blob `1e4c54d4ff1d2001e5e94d5229a35f973030dd7f`.

- Domain authority: Condition and maintenance execution.
- Accounting authority: Capitalisation, expense and impairment treatment.
- Acceptance: Consume verified work and cost evidence; fully depreciated is not disposed; distinguish repair from qualifying improvement.
- Migration: preserve existing public capabilities; verify full contracts and consumer parity before relocation.

## Shared contract
Use canonical Common economic events, versioned evidence and explicit accounting context. No consumer-specific dispatch, reverse dependency, duplicate ledger, mathematical engine or operational register. Missing dependencies block implementation. No Common or Calculations Rust inspected. No repository writes.
