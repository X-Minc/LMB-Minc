// VODKA openNR 310.9.16.0. Keep aligned with the direct ABI in larp-gpu.
use sha2::{Digest, Sha256};
use std::io::{self, Read};

const PIN: &str = "CDFA6C1EC784867182164C7836F324F087B5C9F374D0C9FE46F54999FEABF3ED";

pub fn matches_model(mut reader: impl Read) -> io::Result<bool> {
    let mut hash = Sha256::new();
    io::copy(&mut reader, &mut hash)?;
    Ok(format!("{:X}", hash.finalize()) == PIN)
}

#[cfg(test)]
mod tests {
    #[test]
    fn reject_unrecognized_images() {
        assert!(!super::matches_model(&b"MZ"[..]).unwrap());
        assert!(!super::matches_model(io::empty()).unwrap());
    }
    use std::io;
}
