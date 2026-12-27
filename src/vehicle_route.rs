// Vehicle class values are from the existing verified GTA VI model-info reader.
// Prefer class over wheel count so quads and other multi-wheel vehicles are unchanged.
pub fn controller_only(model_type: Option<u32>, count: u32) -> bool {
    match model_type {
        Some(7 | 8) => true,
        Some(_) => false,
        None => count == 2,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn motorcycles_and_bikes(){assert!(controller_only(Some(7),2));assert!(controller_only(Some(8),0));}
    #[test] fn cars_and_quads_unchanged(){assert!(!controller_only(Some(0),4));assert!(!controller_only(Some(2),4));assert!(!controller_only(Some(0),2));}
    #[test] fn unknown_two_wheel_fallback(){assert!(controller_only(None,2));assert!(!controller_only(None,4));assert!(!controller_only(None,0));}
    #[test] fn other_types_unchanged(){for kind in [1,5,6,9,10,11,12,13]{assert!(!controller_only(Some(kind),2));}}
}