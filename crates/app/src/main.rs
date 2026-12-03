//! wadatumi application entry point.
//!
//! The app crate wires the layers together (dependency injection) and owns
//! the GUI. It must reach protocols and infrastructure only through the
//! ports and use cases of `wadatumi-core`; GUI code never calls network code
//! directly (see ADR 0001). The GUI itself is introduced in proof-of-concept
//! stage B.

fn main() {
    // Composition root placeholder: wiring is added together with the GUI.
    let _ = (
        wadatumi_core::APP_NAME,
        wadatumi_protocols::app_name(),
        wadatumi_infrastructure::app_name(),
    );
}
