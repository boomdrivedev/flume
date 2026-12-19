//! flume host's main checkout of each repository of each drive that the
//! accounts' `host.toml` files name, and each drive's VS Code workspace
//! beside them where the host's own `host.toml` asks
//! (flume-host-keeps-a-main-checkout-of-each-repository,
//! flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked).
//! A main checkout is no place
//! (one-live-place-for-each-repository-kind-and-name).

pub mod code_workspace;
pub mod drives;
pub mod lacks;
pub mod view;
