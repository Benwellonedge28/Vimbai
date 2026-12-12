//! Verify an exported policy approval receipt using an independently trusted public key.
#![forbid(unsafe_code)]

use std::{env, error::Error, fs, io, process::ExitCode};

use vimbai_service_security::zero_trust::receipt::verify_receipt;

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args_os().skip(1);
    let key = arguments
        .next()
        .filter(|_| arguments.next().is_none())
        .ok_or("usage: verify-policy-receipt TRUSTED_PUBLIC_KEY.der < receipt.json")?;
    let trusted = fs::read(key)?;
    let receipt = serde_json::from_reader(io::stdin().lock())?;
    let verified = verify_receipt(&trusted, &receipt)?;
    println!("{}", serde_json::to_string_pretty(&verified)?);
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
