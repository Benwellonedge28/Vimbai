//! Writing off a receivable: needs an approved reason and a verified effect. The original invoice and the allowance before
//! it are kept.

pub struct WriteOff<'a> {
    pub invoice: &'a str,
    pub reason: Option<&'a str>,
    pub approved: bool,
    pub effect_verified: bool,
}

pub fn written_off(write_off: &WriteOff) -> Result<(), String> {
    if write_off.reason.is_none() || !write_off.approved {
        return Err(format!(
            "Writing off {} needs an approved reason.",
            write_off.invoice
        ));
    }
    if !write_off.effect_verified {
        return Err("The write-off has no verified effect yet.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_off_needs_reason_and_effect() {
        assert!(written_off(&WriteOff {
            invoice: "inv-9",
            reason: Some("liquidation"),
            approved: true,
            effect_verified: false
        })
        .is_err());
        assert!(written_off(&WriteOff {
            invoice: "inv-9",
            reason: Some("liquidation"),
            approved: true,
            effect_verified: true
        })
        .is_ok());
    }
}
