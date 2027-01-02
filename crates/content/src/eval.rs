//! Expression evaluator + template renderer.
//!
//! The implementation lives in `mathnx_math::expr` so the pure math crate can
//! host-test it without any content/app dependencies. This module keeps the
//! historical `mathnx_content::eval` path stable.

pub use mathnx_math::expr::{eval_expr, fmt_num, gcd_i64, render_template};
