//! Bind context to an exact command and supplied policy snapshot.

use crate::transaction_security::replay::request_binding;

use crate::foundation::errors::SecurityError;

use super::{
    action::Action, authentication_evidence::AuthenticationEvidence,
    builder::SecurityContext, policy_snapshot::PolicySnapshot,
    resource::Resource, subject::Subject,
};

pub struct TransactionContext {
    original_authentication: AuthenticationEvidence,
    subject: Subject,
    organisation: Option<String>,
    resource: Resource,
    action: Action,
    snapshot: PolicySnapshot,
    command_sha256: String,
}

impl TransactionContext {
    /// The executor supplies the command bytes it actually intends to apply.
    /// Delegation requires a separate authority before a different subject can be used.
    pub fn for_actor(
        context: &SecurityContext,
        resource: Resource,
        action: Action,
        snapshot: PolicySnapshot,
        canonical_command: &[u8],
        now: i64,
    ) -> Result<Self, SecurityError> {
        context.require_current(now)?;
        let book = &context.scope().book_id;
        if resource.book_id() != book.as_str() {
            return Err(SecurityError::ScopeMismatch);
        }
        snapshot.require_book(book)?;
        Ok(Self {
            original_authentication: context.authentication().clone(),
            subject: Subject::same_as_actor(context.actor()),
            organisation: context.organisation().id().map(str::to_owned),
            resource,
            action,
            snapshot,
            command_sha256: request_binding::digest(canonical_command),
        })
    }

    /// Compare with evidence obtained by the executing authority. Perform
    /// the comparison under its write fence before committing any effect.
    pub fn require_same_operation(
        &self,
        context: &SecurityContext,
        resource: &Resource,
        action: &Action,
        snapshot: &PolicySnapshot,
        canonical_command: &[u8],
        now: i64,
    ) -> Result<(), SecurityError> {
        context.require_current(now)?;
        self.original_authentication.require_current(now)?;
        if context.actor() != self.original_authentication.actor()
            || context.provenance() != self.original_authentication.provenance()
            || context.scope().book_id.as_str() != self.resource.book_id()
            || context.organisation().id() != self.organisation.as_deref()
        {
            return Err(SecurityError::ScopeMismatch);
        }
        self.snapshot.require_same(snapshot)?;
        if resource != &self.resource
            || action != &self.action
            || request_binding::digest(canonical_command) != self.command_sha256
        {
            return Err(SecurityError::OperationChanged);
        }
        Ok(())
    }

    pub fn subject(&self) -> &Subject {
        &self.subject
    }
}
