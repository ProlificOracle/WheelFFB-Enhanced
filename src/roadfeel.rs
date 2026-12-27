#[derive(Clone, Copy, Default)]
pub struct Sample {
    pub fwd: f32, pub lat: f32, pub vz: f32, pub vx: f32, pub vy: f32, pub fx: f32, pub fy: f32,
    pub roll: f32, pub pitch: f32, pub susp: [f32; 2], pub ground: bool, pub offroad: bool,
}
#[derive(Clone, Copy, Default)]
pub struct Output { pub kick: f32, pub bump: f32, pub road: f32, pub pulse: f32 }
#[derive(Default)]
pub struct RoadFeel {
    prev: Option<Sample>, elapsed: f32, kick: f32, bump: f32, phase: f32,
}
impl RoadFeel {
    pub fn reset(&mut self) { *self=Self::default(); }
    pub fn update(&mut self, s: Sample, dt:f32, gain:f32, steer:f32, brake:f32) -> Output {
        if ![s.fwd,s.lat,s.vz,s.vx,s.vy,s.fx,s.fy,s.roll,s.pitch,s.susp[0],s.susp[1],dt,gain,steer,brake].iter().all(|v|v.is_finite()) || dt>0.15 || dt<=0.0 || gain<=0.02 {
            self.reset(); return Output::default();
        }
        let dt=dt.clamp(0.001,0.1);
        self.kick*=(-dt/0.10).exp();
        self.bump*=(-dt/0.16).exp();
        self.phase=(self.phase+dt*9.0).fract();
        let speed=s.fwd.hypot(s.lat);
        let g=gain.clamp(0.0,1.3);
        self.elapsed+=dt;
        if self.prev.is_none() { self.prev=Some(s); self.elapsed=0.0; }
        if self.elapsed>=0.045 {
            let p=self.prev.unwrap();
            let prev_speed=p.fwd.hypot(p.lat);
            let dvx=s.vx-p.vx; let dwy=s.vy-p.vy;
            let h=s.fx.hypot(s.fy);
            let dvy=if h>0.5 { (dvx*s.fy-dwy*s.fx)/h } else { 0.0 };
            let dz=(s.vz-p.vz).abs();
            let dl=s.susp[0]-p.susp[0]; let dr=s.susp[1]-p.susp[1];
            let drl=s.roll-p.roll; let dpt=(s.pitch-p.pitch).abs();
            let span=self.elapsed;
            let heading_change=(s.fx-p.fx).hypot(s.fy-p.fy);
            if (s.ground || p.ground) && speed.max(prev_speed)>1.2 && span<0.15 {
                let travel=(dl.abs()+dr.abs()-0.045).max(0.0);
                // Body shock fallback: suspension in this build may be all zero.
                // Vertical shock + body attitude or ground transition confirms a smaller curb.
                let contact_change=s.ground!=p.ground;
                let vertical=(dz-0.28).max(0.0);
                let body_confirm=contact_change || drl.abs()>0.009 || dpt>0.012;
                let curb=travel>0.045 || dz>0.62 || (dz>0.30 && body_confirm);
                let lon_threshold=(15.0+brake.clamp(0.0,1.0)*12.0)*span;
                let lon=(prev_speed-speed-lon_threshold).max(0.0);
                // Ordinary turning and drift cannot generate an uncorroborated directional impulse.
                let side=(dvy.abs()-24.0*span-0.35).max(0.0);
                let impact=prev_speed>2.0 && (lon>0.55 || (side>1.1 && heading_change<0.08 && steer.abs()<0.18));
                if curb || impact {
                    let strength=if curb {0.10+travel*0.8+vertical*0.20} else {0.10+lon.max(side)*0.13};
                    let amp=(strength*g).clamp(0.0,0.34);
                    if self.bump<0.035 { self.phase=0.0; }
                    self.bump=self.bump.max(amp);
                    // Only asymmetric wheel travel or roll during a confirmed curb gives a signed pull.
                    // A collision without known side is a balanced pulse, not a random steering yank.
                    let dir=if curb && (dl-dr).abs()>0.075 {(dl-dr).signum()}
                        else if curb && drl.abs()>0.018 {drl.signum()}
                        else if impact && side>1.1 && lon>0.55 && heading_change<0.08 {-dvy.signum()} else {0.0};
                    let k=dir*(amp*0.40).min(0.12);
                    if k.abs()>self.kick.abs(){self.kick=k;}
                }
            }
            self.prev=Some(s); self.elapsed=0.0;
        }
        let road=if s.ground && speed>1.0 {
            (speed/20.0).clamp(0.0,1.0)*(if s.offroad {0.13} else {0.018})*g
        } else {0.0};
        // Balanced, time-bounded constant-force texture for hardware that masks sine effects.
        let pulse=if self.bump>0.025 {(self.phase*std::f32::consts::TAU).sin()*(self.bump*0.62).min(0.18)} else {0.0};
        Output {kick:self.kick,bump:self.bump,road,pulse}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn s(v:f32)->Sample{Sample{fwd:v,vy:v,fy:1.0,ground:true,..Default::default()}}
    #[test] fn steady_and_braking(){let mut f=RoadFeel::default();f.update(s(10.),0.05,1.,0.,0.);let x=f.update(s(9.6),0.05,1.,0.,1.);assert_eq!(x.bump,0.);}
    #[test] fn curb_without_suspension(){let mut f=RoadFeel::default();f.update(s(10.),0.05,1.,0.,0.);let mut b=s(10.);b.vz=0.8;b.roll=0.035;let x=f.update(b,0.05,1.,0.,0.);assert!(x.bump>0.15 && x.kick.abs()<=0.12);let x=f.update(b,0.02,1.,0.,0.);assert!(x.pulse.abs()>0.04 && x.pulse.abs()<=0.18);}
    #[test] fn suspension_curb(){let mut f=RoadFeel::default();f.update(s(10.),0.05,1.,0.,0.);let mut b=s(10.);b.susp=[0.25,0.];let x=f.update(b,0.05,1.,0.,0.);assert!(x.bump>0.15 && x.kick>0.);}
    #[test] fn ordinary_turn_not_impact(){let mut f=RoadFeel::default();f.update(s(20.),0.05,1.,0.,0.);let mut b=s(20.);b.fwd=19.6;b.lat=3.98;b.fx=-0.199;b.fy=0.98;b.vx=2.;let x=f.update(b,0.05,1.,0.25,0.);assert_eq!(x.kick,0.);assert_eq!(x.bump,0.);}
    #[test] fn collision_head_on_no_random_yank(){let mut f=RoadFeel::default();f.update(s(15.),0.05,1.,0.,0.);let x=f.update(s(9.),0.05,1.,0.,0.);assert!(x.bump>0.2);assert_eq!(x.kick,0.);}
    #[test] fn mirrored_curbs(){let mut a=RoadFeel::default();let mut b=RoadFeel::default();a.update(s(10.),0.05,1.,0.,0.);b.update(s(10.),0.05,1.,0.,0.);let mut l=s(10.);l.vz=0.8;l.roll=0.04;let mut r=l;r.roll=-0.04;assert!((a.update(l,0.05,1.,0.,0.).kick+b.update(r,0.05,1.,0.,0.).kick).abs()<0.001);}
    #[test] fn reset_invalid(){let mut f=RoadFeel::default();f.update(s(10.),0.05,1.,0.,0.);let x=f.update(s(1.),0.3,1.,0.,0.);assert_eq!(x.bump,0.);assert_eq!(x.kick,0.);}
}
