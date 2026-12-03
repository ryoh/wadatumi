//! Domain core of wadatumi.
//!
//! This crate holds models, ports (traits) and use cases. It must stay
//! independent of the GUI, protocol implementations and OS adapters; those
//! depend on this crate, never the other way around (see ADR 0001).

pub mod job;
pub mod listing;

/// Name of the application, shared by all layers.
pub const APP_NAME: &str = "wadatumi";

#[cfg(test)]
mod tests {
    use super::APP_NAME;

    #[test]
    fn app_name_is_stable() {
        assert_eq!(APP_NAME, "wadatumi");
    }
}
