<!-- Qualified enrolment approval; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve exact plan scope and condition receipt.

# Does not own

This file does not own establishing coverage, deduction or fund receipt.

# Invariants

Admission requires effective scoped approval; payroll deduction is not enrolment approval or coverage evidence.

# Integration

~~~text
Plan edition and current approval receipt
   ↓
Qualified enrolment approval
   ↓
Benefits qualification view
~~~

# Scalability

Page active eligible scopes.

# Determinism

Pin approval to plan edition and term.

# Resource safety

No inferred insurance or payout status.

# Errors

ApprovalMismatch and CoverageUnverified.

# Serialization

Keep approval, enrolment and external status fields separate.

# Testing

**Proposed; NotRun.** Deduction-only fixture does not confirm coverage.
