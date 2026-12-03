//! Infrastructure adapters for wadatumi: local file system, database,
//! settings, credential storage and OS integration.
//!
//! Implementations of the ports defined in `wadatumi-core`. This crate may
//! depend on `wadatumi-core` only; it must not depend on the GUI or on
//! `wadatumi-protocols` (see ADR 0001).

/// Returns the application name as seen from the infrastructure layer.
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
