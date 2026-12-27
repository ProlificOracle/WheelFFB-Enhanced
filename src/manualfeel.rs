// Manual Transmission-style wheel dynamics, independent implementation of its
// observable physics model using the GTA VI wheel telemetry, not GTA V offsets.
// G920 baseline: 4x suspension detail, 0.5 detail cap, 2.5x collision gain,
// speed-dependent damper 100->40 at 6.4 m/s, progressive response profile.
#[derive(Clone,Copy,Debug,Default)]
pub struct Wheel {pub depth:f32,pub load:f32,pub lat:f32,pub long:f32,pub slip:f32,pub material:u16,pub offroad:bool,pub contact:bool,pub water:f32,pub puddle:bool,pub camber_grip:f32,pub integrity:f32,pub steered:bool}
impl Wheel {
    pub fn valid(self)->bool {
        [self.depth,self.load,self.lat,self.long,self.slip].iter().all(|x|x.is_finite())
            && (0.0..1.0).contains(&self.depth) && (0.0..=60000.0).contains(&self.load)
            && self.lat.abs()<100.0 && self.long.abs()<150.0 && self.slip.abs()<25.0
            && (!self.contact || (self.material!=0 && self.load>20.0))
    }
    pub fn grip(self)->f32 {
        // Surface IDs are measured, grip coefficients are conservative estimates.
        let terrain=match self.material {
            0x15|0x30|0xbf|0xcc=>0.72, // grass
            0x2d|0x5f|0x16=>0.78, // dirt/rough
            0xb9|0xbb|0xbe|0xc1|0xc2|0xcf|0x3b=>0.68, // wet dirt observed in research
            _=>if self.offroad{0.80}else{1.0}
        };
        let wet=if self.puddle{0.68}else{1.0-(self.water.max(0.0)*3.0).clamp(0.0,0.35)};
        let camber=if self.camber_grip.is_finite()&&(0.3..=1.5).contains(&self.camber_grip){self.camber_grip.clamp(0.65,1.1)}else{1.0};
        let damage=if self.integrity.is_finite()&&self.integrity<0.5{0.25}else{1.0};
        terrain*wet*camber*damage
    }
}
#[derive(Clone,Copy,Default,Debug)]
pub struct Feel {pub blend:f32,pub sat:f32,pub detail:f32,pub thud:f32,pub road:f32,pub valid:bool,pub front_load:f32,pub slip_deg:f32,pub grip:f32,pub damper:f32,pub contact_ratio:f32}
#[derive(Default)]
pub struct ManualFeel {last:[Option<f32>;4],detail_v:[f32;4],load:[f32;4],slip:[f32;4],static_front:f32,blend:f32,elapsed:f32,long_loss:f32,grip:[f32;4],detail_hold:f32,thud_hold:f32}
pub fn profile(x:f32,optimal:f32)->f32{
    let x=x.clamp(0.0,1.0);
    let gamma=(1.6-(optimal-7.5)*(0.6/17.5)).clamp(1.0,1.6);
    // Progressive cubic-like response with a linear onset and unity saturation.
    x+(1.0-x)*x.powf(gamma)*(1.0+gamma*(1.0-x))
}
pub fn slip_response(slip:f32,optimal:f32)->f32{
    if !slip.is_finite(){return 0.0}
    // Two degrees of measured straight-line tyre noise; then increasing torque
    // to the lateral grip peak, followed by loss of pneumatic trail.
    let a=(slip.abs()-0.8).max(0.0);
    let peak=(optimal-0.8).max(2.0);
    let norm=if a<peak{a/peak}else{(1.0-(a-peak)/(1.5*peak)).max(0.0)};
    profile(norm,optimal)*slip.signum()
}
pub fn slip_curve(slip:f32)->f32{slip_response(slip,8.0)}
impl ManualFeel {
    pub fn reset(&mut self){*self=Self::default();}
    pub fn update(&mut self,w:[Option<Wheel>;4],speed:f32,mass:f32,dt:f32,road_gain:f32,front_dir:f32)->Feel {
        if !dt.is_finite()||dt<=0.0||dt>0.15||!speed.is_finite(){self.reset();return Feel::default()}
        let dt=dt.clamp(0.001,0.05);
        let n=w.iter().flatten().count();
        let valid=n>=2&&w.iter().flatten().all(|x|x.valid());
        let total=w.iter().flatten().map(|x|x.load).sum::<f32>();
        let expected=if mass.is_finite()&&mass>150.0{mass*9.81}else{15000.0};
        let on=w.iter().flatten().filter(|x|x.contact).count();
        // Airborne is valid data and must release the steering rack, not re-enable a synthetic spring.
        let usable=valid && ((on==0 && total<expected*0.4)||(on>0&&total>expected*0.05&&total<expected*3.0));
        if !usable{self.reset();return Feel::default()}
        self.blend+=(1.0-self.blend)*(1.0-(-dt/0.18).exp());
        let have_flags=w.iter().flatten().any(|x|x.steered);
        let steer=|i:usize|w[i].is_some_and(|x|if have_flags{x.steered}else if n==2{i==1}else{i<2});
        let front=w.iter().enumerate().filter(|(i,_)|steer(*i)).filter_map(|(_,w)|*w).map(|x|x.load).sum::<f32>();
        if self.static_front<=0.0 && front>expected*0.10{self.static_front=front;}
        if speed<1.0&&front>expected*0.10{self.static_front+=(front-self.static_front)*(1.0-(-dt/2.0).exp());}
        let fade=((speed-0.5)/1.5).clamp(0.0,1.0);
        let alpha=1.0-(-dt/0.085).exp();
        self.elapsed+=dt;
        if self.elapsed>=0.018{
            let span=self.elapsed;self.elapsed=0.0;
            for i in 0..4{
                if let Some(x)=w[i] {
                    if x.contact&&x.depth>0.0 {
                        let v=match self.last[i] {Some(p) if (x.depth-p).abs()<0.16=>((x.depth-p)/span).clamp(-3.0,3.0),_=>0.0};
                        self.detail_v[i]=self.detail_v[i]*0.20+v*0.80;
                        self.last[i]=Some(x.depth);
                    }else{self.detail_v[i]=0.0;self.last[i]=None;}
                }
            }
        }
        let mut nc=0.0;let mut grounded=0.0;let mut front_load=0.0;let mut max_load=0.0f32;let mut grip=0.0;let mut weighted=0.0;let mut angle_weight=0.0;let mut long_loss=0.0;
        for i in 0..4 {
            let Some(x)=w[i] else{continue};
            let load=if x.contact{x.load}else{0.0};
            self.load[i]+=(load-self.load[i])*alpha;
            let angle=if x.contact&&x.long.abs()>1.2{x.lat.atan2(x.long.abs()).to_degrees()}else{0.0};
            self.slip[i]+=(angle-self.slip[i])*alpha;
            let g=x.grip();if self.grip[i]==0.0{self.grip[i]=g;}else{self.grip[i]+=(g-self.grip[i])*alpha;}
            if steer(i){
                nc+=1.0;if x.contact{grounded+=1.0;} front_load+=self.load[i];max_load=max_load.max(self.load[i]);
                grip+=self.grip[i];let optimum=if x.offroad{11.0}else{8.0};
                weighted+=slip_response(self.slip[i],optimum)*self.grip[i]*self.load[i];
                angle_weight+=self.slip[i]*self.load[i];
                if x.contact{long_loss+=x.slip.abs().min(3.0);}
            }
        }
        if nc==0.0{return Feel::default()}
        let contact_ratio=grounded/nc;
        let nominal=(self.static_front.max(expected*0.20)/nc).max(100.0);
        let raw_ratio=(max_load/nominal).clamp(0.0,1.7);
        let transfer=if raw_ratio<1.0{raw_ratio.powf(2.5)}else{raw_ratio};
        let mean=if front_load>100.0{weighted/front_load}else{0.0};
        let slip_deg=if front_load>100.0{angle_weight/front_load}else{0.0};
        let loss=long_loss/nc;
        let loss_tau=if loss>self.long_loss{0.32}else{0.10};
        self.long_loss+=(loss-self.long_loss)*(1.0-(-dt/loss_tau).exp());
        let long_mult=(1.0-self.long_loss*0.8).clamp(0.2,1.0);
        let blend=self.blend*fade*if front_dir>0.5{0.90}else{0.0};
        let sat=(-mean*transfer*long_mult*fade*contact_ratio).clamp(-0.82,0.82);
        // Suspension speed in m/s; 4x detail maps to 0.4 normalized per m/s.
        // Matched left/right movement cancels, unlike an arbitrary impact yank.
        let road_gain=road_gain.clamp(0.0,1.3);
        let dv=if n>2{self.detail_v[0]-self.detail_v[1]}else{0.0};
        let detail_now=(dv*0.70*road_gain*fade).clamp(-0.55,0.55);
        let common=(self.detail_v[0]+self.detail_v[1])*0.5+0.25*(self.detail_v[2]+self.detail_v[3]);
                let thud_now=(common.abs()*0.32*fade*road_gain).min(0.42);
        // Preserve a short coherent pulse over several hardware updates, rather than treating
        // a curb as a single frame. No pulse below a small telemetry noise threshold.
        self.detail_hold*=(-dt/0.060).exp();
        self.thud_hold*=(-dt/0.075).exp();
        if detail_now.abs()>0.025 && detail_now.abs()>self.detail_hold.abs(){self.detail_hold=detail_now;}
        if thud_now>0.025 && thud_now>self.thud_hold{self.thud_hold=thud_now;}
        if grounded==0.0 || fade==0.0 {self.detail_hold=0.0;self.thud_hold=0.0;}
        let detail=if self.detail_hold.abs()>0.004{self.detail_hold}else{0.0};
        let thud=if self.thud_hold>0.004{self.thud_hold}else{0.0};
        let offroad=w.iter().flatten().any(|x|x.offroad);
        let wet=w.iter().flatten().any(|x|x.puddle||x.water>0.04);
        let road=fade*(if offroad{0.11}else if wet{0.035}else{0.012})*road_gain;
        let grip=(grip/nc).clamp(0.0,1.2);
        let damper=(1.0-0.60*(speed/6.4).clamp(0.0,1.0))*grip*contact_ratio;
        Feel{blend,sat,detail,thud,road,valid:true,front_load,slip_deg,grip,damper,contact_ratio}
    }
}
pub fn brake_curve(v:f32)->f32 {if v.is_finite()&&v>0.0{0.25+0.75*v.clamp(0.0,1.0)}else{0.0}}
pub fn car_lock(n:u32,boat:bool,configured:f32)->f32{if boat{360.0}else if n==2{180.0}else{configured.clamp(180.0,1080.0)}}
pub fn soft_wall(unclamped:f32)->f32{unclamped.signum()*((unclamped.abs()-1.0)/0.12).clamp(0.0,1.0)*0.9}
#[derive(Default)]
pub struct Collision {prev:Option<[f32;2]>,elapsed:f32,pending:Option<([f32;2],f32)>,cooldown:f32}
impl Collision{
    pub fn reset(&mut self){*self=Self::default();}
    pub fn update(&mut self,v:[f32;2],fwd:[f32;2],dt:f32,brake:f32)->f32{
        if !dt.is_finite()||dt<=0.0||dt>0.15||!v.iter().chain(fwd.iter()).all(|x|x.is_finite()){self.reset();return 0.0}
        self.cooldown=(self.cooldown-dt).max(0.0);
        self.elapsed+=dt;
        if self.prev.is_none(){self.prev=Some(v);self.elapsed=0.0;return 0.0}
        if self.elapsed<0.045{return 0.0}
        let p=self.prev.replace(v).unwrap();let span=self.elapsed;self.elapsed=0.0;
        let norm=fwd[0].hypot(fwd[1]);if norm<0.8||norm>1.2{self.pending=None;return 0.0}
        let mut out=0.0;
        if let Some((target,amp))=self.pending.take(){
            // A second sample confirms the change, rejecting single-frame zero/spike.
            let err=(v[0]-target[0]).hypot(v[1]-target[1]);
            if err<2.0 && self.cooldown<=0.0{out=amp;self.cooldown=0.35;}
        }
        let d=[v[0]-p[0],v[1]-p[1]];
        let decel=-(d[0]*fwd[0]+d[1]*fwd[1])/norm/span;
        let side=(d[0]*fwd[1]-d[1]*fwd[0]).abs()/norm/span;
        let prev_speed=p[0].hypot(p[1]);
        // GTA V's collision channel uses >5g longitudinal acceleration. Include side
        // shocks only at similarly high acceleration, not routine lateral cornering.
        let threshold=39.24+brake.clamp(0.0,1.0)*12.0;
        if prev_speed>3.0 && self.cooldown<=0.0 && (decel>threshold||side>55.0){
            let g=decel.max(side)/9.81; let amp=((0.05+((g-4.0)/46.0).clamp(0.0,1.0)*0.95)*3.5).clamp(0.20,0.70);
            self.pending=Some((v,amp));
        }
        out
    }
}
#[cfg(test)]
mod tests{
use super::*;
fn ws()->[Option<Wheel>;4]{[Some(Wheel{depth:0.14,load:4000.,lat:0.,long:10.,slip:0.,material:174,offroad:false,contact:true,camber_grip:1.0,integrity:1.0,..Default::default()});4]}
#[test]fn brake(){assert_eq!(brake_curve(0.),0.);assert!((brake_curve(0.1)-0.325).abs()<0.001);assert_eq!(brake_curve(1.),1.);}
#[test]fn slip_peak(){assert!(slip_curve(8.)>slip_curve(25.));assert_eq!(slip_curve(0.5),0.);assert_eq!(slip_curve(-8.),-slip_curve(8.));}
#[test]fn curb_mirror(){let mut l=ManualFeel::default();let mut r=ManualFeel::default();let w=ws();l.update(w,10.,1600.,0.03,1.,10.);r.update(w,10.,1600.,0.03,1.,10.);let mut a=w;let mut b=w;a[0].as_mut().unwrap().depth+=0.055;b[1].as_mut().unwrap().depth+=0.055;let x=l.update(a,10.,1600.,0.03,1.,10.);let y=r.update(b,10.,1600.,0.03,1.,10.);assert!(x.detail>0.08&&y.detail< -0.08);assert!((x.detail+y.detail).abs()<0.001);}
#[test]fn no_wrong_offset(){let mut f=ManualFeel::default();let mut w=ws();w[0].as_mut().unwrap().load=f32::NAN;assert!(!f.update(w,10.,1600.,0.03,1.,10.).valid);}
#[test]fn straight_quiet(){let mut f=ManualFeel::default();for _ in 0..40 {let x=f.update(ws(),10.,1600.,0.025,1.,10.);assert_eq!(x.detail,0.);assert_eq!(x.sat,0.);}}
#[test]fn genuine_slip_and_load(){let mut f=ManualFeel::default();let mut w=ws();w[0].as_mut().unwrap().lat=-1.4;w[1].as_mut().unwrap().lat=-1.4;let mut x=Feel::default();for _ in 0..35{x=f.update(w,10.,1600.,0.025,1.,10.);}assert!(x.sat>0.20&&x.blend>0.7);}
#[test]fn collision_confirm_and_glitch(){let mut c=Collision::default();c.update([0.,20.],[0.,1.],0.05,0.);assert_eq!(c.update([0.,10.],[0.,1.],0.05,0.),0.);assert!(c.update([0.,9.8],[0.,1.],0.05,0.)>0.15);c.reset();c.update([0.,20.],[0.,1.],0.05,0.);c.update([0.,0.],[0.,1.],0.05,0.);assert_eq!(c.update([0.,20.],[0.,1.],0.05,0.),0.);}
#[test]fn braking_no_collision(){let mut c=Collision::default();c.update([0.,20.],[0.,1.],0.05,1.);assert_eq!(c.update([0.,19.5],[0.,1.],0.05,1.),0.);assert_eq!(c.update([0.,19.],[0.,1.],0.05,1.),0.);}
}

#[cfg(test)]
mod parity_tests{
use super::*;
fn wheel()->Wheel{Wheel{depth:0.14,load:4000.,lat:-1.2,long:12.,material:174,contact:true,camber_grip:1.,integrity:1.,..Default::default()}}
fn settle(w:[Option<Wheel>;4],speed:f32)->Feel{let mut f=ManualFeel::default();let mut v=Feel::default();for _ in 0..80{v=f.update(w,speed,1600.,0.025,1.,speed);}v}
#[test]fn wet_grass_grip(){let dry=settle([Some(wheel());4],12.);let mut a=wheel();a.material=0x15;a.offroad=true;a.puddle=true;let wet=settle([Some(a);4],12.);assert!(wet.grip<dry.grip&&wet.sat.abs()<dry.sat.abs()&&wet.damper<dry.damper);}
#[test]fn front_airborne(){let mut a=wheel();a.contact=false;a.load=0.;let v=settle([Some(a),Some(a),Some(wheel()),Some(wheel())],12.);assert!(v.valid&&v.sat==0.&&v.damper==0.);}
#[test]fn airborne_all(){let mut a=wheel();a.contact=false;a.load=0.;let v=settle([Some(a);4],12.);assert!(v.valid&&v.contact_ratio==0.&&v.sat==0.);}
#[test]fn lock_and_damper(){assert_eq!(car_lock(4,false,720.),720.);assert_eq!(car_lock(2,false,720.),180.);assert_eq!(car_lock(0,true,720.),360.);assert_eq!(soft_wall(0.99),0.);assert!(soft_wall(1.12)>0.8);let low=settle([Some(wheel());4],1.);let high=settle([Some(wheel());4],15.);assert!(low.damper>high.damper);}
#[test]fn symmetric_road(){let mut m=ManualFeel::default();let mut w=[Some(wheel());4];m.update(w,12.,1600.,0.025,1.,12.);for x in w.iter_mut().take(2){x.as_mut().unwrap().depth+=0.05;}let f=m.update(w,12.,1600.,0.025,1.,12.);assert!(f.detail.abs()<0.001&&f.thud>0.05);}
#[test]fn brake_slip_reduces_torque(){let a=settle([Some(wheel());4],12.);let mut x=wheel();x.slip=1.5;let b=settle([Some(x);4],12.);assert!(b.sat.abs()<a.sat.abs()*0.5);}
}
#[cfg(test)]
mod r6_tests {
use super::*;
fn wheels()->[Option<Wheel>;4]{[Some(Wheel{depth:0.14,load:4000.,long:10.,material:174,contact:true,camber_grip:1.,integrity:1.,..Default::default()});4]}
#[test]fn curb_pulse_persists_and_releases(){
 let mut f=ManualFeel::default();let mut w=wheels();
 f.update(w,10.,1600.,0.025,1.,10.);
 w[0].as_mut().unwrap().depth+=0.025;
 let a=f.update(w,10.,1600.,0.025,1.,10.);assert!(a.detail>0.30 && a.detail<=0.55);
 let b=f.update(w,10.,1600.,0.025,1.,10.);assert!(b.detail>0.15 && b.detail<=a.detail);
 for _ in 0..30{f.update(w,10.,1600.,0.025,1.,10.);}
 assert!(f.update(w,10.,1600.,0.025,1.,10.).detail.abs()<0.01);
}
#[test]fn noise_not_a_curb(){
 let mut f=ManualFeel::default();let mut w=wheels();f.update(w,10.,1600.,0.025,1.,10.);
 w[0].as_mut().unwrap().depth+=0.0002;assert_eq!(f.update(w,10.,1600.,0.025,1.,10.).detail,0.);
}
#[test]fn collision_strength_bounded(){
 let mut c=Collision::default();c.update([0.,20.],[0.,1.],0.05,0.);
 c.update([0.,10.],[0.,1.],0.05,0.);let a=c.update([0.,9.8],[0.,1.],0.05,0.);
 assert!(a>=0.50&&a<=0.70);
}
}