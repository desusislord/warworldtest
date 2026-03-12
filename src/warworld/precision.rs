// If the "double_precision" feature is enabled in Cargo.toml, use f64

#[cfg(feature = "double_precision")]
pub type Real = f64;

// If "double_precision" is NOT enabled, default to f32
#[cfg(not(feature = "double_precision"))]
pub type Real = f32;
