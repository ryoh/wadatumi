//! Protocol adapters (FTP, FTPS, SFTP) for wadatumi.
//!
//! Implementations of the ports defined in `wadatumi-core`. This crate may
//! depend on `wadatumi-core` only; it must not depend on the GUI or on
//! `wadatumi-infrastructure` (see ADR 0001).

/// Returns the application name as seen from the protocol layer.
#[must_use]
pub fn app_name() -> &'static str {
    wadatumi_core::APP_NAME
}

#[cfg(test)]
mod tests {
    #[test]
    fn depends_on_core() {
        assert_eq!(super::app_name(), wadatumi_core::APP_NAME);
    }
}
