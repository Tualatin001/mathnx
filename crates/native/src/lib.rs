//! MathNX native binaries & C ABI:
//! * `cli` — headless `mathnx` verifier/exercise CLI
//! * `server` — axum YAML API + static host for `dist/`
//! * `abi` — stable C ABI surface over `mathnx-runtime`

pub mod abi;
pub mod cli;
mod save;
pub mod server;
