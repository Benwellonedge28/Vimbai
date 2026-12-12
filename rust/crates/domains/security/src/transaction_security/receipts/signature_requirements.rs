//! Sign only receipts reconstructed from committed ledger evidence.

use std::io::Read;

use p256::ecdsa::VerifyingKey;
use serde_json::Value;
use vimbai_store::StoreError;

use crate::{
    access_evidence::integrity::signature_contract::ApprovalSigner,
    cryptographic_policy::{domain_separation::DocumentPurpose, provider_requirements},
};

use super::model::ConfirmedOfflineJournal;

pub struct OfflineReceiptSigner {
    signer: ApprovalSigner,
    pinned: VerifyingKey,
}

impl OfflineReceiptSigner {
    pub fn from_provider(reader: impl Read, pinned_spki: &[u8]) -> Result<Self, StoreError> {
        let signer = ApprovalSigner::from_reader(reader)?;
        let pinned = provider_requirements::verification_key(pinned_spki)?;
        if !signer.matches_key(&pinned) {
            return Err(StoreError::Forbidden(
                "offline receipt key does not match its configured pin".into(),
            ));
        }
        Ok(Self { signer, pinned })
    }

    pub fn sign(&self, receipt: &ConfirmedOfflineJournal) -> Result<Value, StoreError> {
        let document = serde_json::to_value(&receipt.signed_scope)
            .map_err(|_| StoreError::Graph("offline receipt cannot be encoded".into()))?;
        self.signer.sign_for(
            &self.pinned,
            DocumentPurpose::OfflineJournalReceipt,
            &document,
        )
    }
}
