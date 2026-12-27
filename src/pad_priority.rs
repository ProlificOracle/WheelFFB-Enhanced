// Native gamepad gesture arbitration: never replace either part of an intentional
// analog-stick gesture; retain native input through brief neutral transitions.
pub const NATIVE_HOLD_MS:u64=250;
pub fn intentional(x:f32,y:f32)->bool {
    x.is_finite() && y.is_finite() && x.abs()<=1.2 && y.abs()<=1.2 && x.hypot(y)>0.09
}
pub fn hold_active(until:u64,now:u64)->bool {until!=0 && now<until}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn semicircle(){for i in 0..=24{let a=std::f32::consts::PI*i as f32/24.0;assert!(intentional(a.cos(),a.sin()));}}
 #[test]fn neutral_and_drift(){assert!(!intentional(0.,0.));assert!(!intentional(0.03,-0.02));assert!(!intentional(f32::NAN,1.));}
 #[test]fn hold_neutral_crossing(){assert!(hold_active(350,349));assert!(!hold_active(350,350));assert!(!hold_active(0,0));}
}