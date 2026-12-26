# Transport: `src/commercial/transport`

Design only. No Rust file named here exists and every test is **NotRun**. This one page specifies every file in the folder. Governed by [the master design](../../../APPLICATION-DESIGN.md).

## Purpose and scope

Carrying people and goods. The owner is `domains/transport`.

What `_binding`, `_observation`, `_coordination` and `_completion` mean in a file name is defined once, in [Use cases](../../use_cases/mod.rs.md).

## Files

| File | What it does |
| --- | --- |
| `passenger/reservation_binding.rs` | A seat held. |
| `passenger/ticketing_binding.rs` | A ticket issued, changed or cancelled. |
| `passenger/passenger_service_binding.rs` | Whether the journey was made. |
| `passenger/fare_observation.rs` | Fare taken, by whom and how. |
| `freight/freight_order_binding.rs` | A customer asks for goods to be carried. |
| `freight/cargo_receipt_binding.rs` | Goods accepted, with their condition. |
| `freight/custody_binding.rs` | Who is responsible for the goods now. |
| `freight/manifest_binding.rs` | What is on board. |
| `freight/delivery_confirmation.rs` | Delivered in full, in part or refused. |
| `operations/trip_coordination.rs` | One trip from start to end. |
| `operations/vehicle_assignment_binding.rs` | Vehicle and driver, both allowed to work that day. |
| `operations/fuel_consumption_binding.rs` | Fuel used against distance. |
| `operations/maintenance_binding.rs` | Service due, and vehicles that may not be used. |
| `operations/disruption_binding.rs` | Breakdown, delay or accident, and what was done. |
| `financial/driver_payroll_binding.rs` | Trips and allowances sent to Payroll as proposed earnings. |
| `financial/transport_cost_binding.rs` | Cost of a trip. |
| `financial/transport_revenue_binding.rs` | Income of a trip, when it counts as earned. |
| `financial/invoice_binding.rs` | Invoice for freight or charter. |
| `financial/remittance_reconciliation.rs` | What the crew should hand in against what they did. |
| `documents/ticket_document_binding.rs` | The ticket. |
| `documents/waybill_binding.rs` | The waybill. |
| `documents/manifest_document_binding.rs` | The manifest as issued. |
| `documents/proof_of_delivery_binding.rs` | Signature, photograph, time and place. |

Each `mod.rs` in this folder declares its files and holds no logic. Names of types and functions are provisional.

## Rules

- A fare paid before travel is owed to the passenger until the journey, as Accounting decides.
- A difference in cash handed in stays open against the trip until someone explains it. It is not taken from wages automatically.
- Custody passes only when both sides record it. Until then the giver holds it.
- Many vehicles have no signal. Tickets and fares must work offline and join up later.

## Errors

`VehicleNotAvailable`, `DriverNotAllowed(reason)`, `CustodyDisputed`, `RemittanceShort(amount)`.

## Acceptance (NotRun)

| Id | Case | Expected |
| --- | --- | --- |
| TRN-01 | Tickets 200.00, handed in 185.00 | 15.00 open against the trip |
| TRN-02 | Ticket bought today for next week | Not yet income |
| TRN-03 | 80 of 100 boxes accepted | Part delivery; 20 still in custody |
| TRN-04 | Same offline ticket sent twice | One ticket |
