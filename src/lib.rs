
//! Cheap mass-produced robot agents for everyone.
//! Used phones/laptops first, offline-first, hard token/energy budgets,
//! honest cost estimates. Targets are measured goals, not promises.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Device { pub ram_mb: u32, pub disk_mb: u32, pub watts: f64, pub owned: bool }
impl Device {
    pub fn used_phone() -> Self { Self{ram_mb:2048,disk_mb:4096,watts:5.0,owned:true} }
    pub fn ready(&self) -> bool { self.ram_mb>=1024 && self.disk_mb>=256 }
    pub fn hardware_cost_idr(&self) -> u64 { if self.owned {0} else {500_000} }
}
#[derive(Clone, Copy, Debug)]
pub struct Budget { pub max_tokens: u32, pub max_watt_hours: f64 }
impl Budget {
    pub fn saver() -> Self { Self{max_tokens:2000,max_watt_hours:0.1} }
    pub fn allows(&self, tokens: u32, watt_hours: f64) -> bool { tokens<=self.max_tokens && watt_hours<=self.max_watt_hours }
    /// Saver mode drops optional work, never safety checks.
    pub fn plan(&self, essential_tokens: u32, optional_tokens: u32) -> (u32,bool) {
        if essential_tokens+optional_tokens<=self.max_tokens {(essential_tokens+optional_tokens,true)}
        else {(essential_tokens.min(self.max_tokens),false)}
    }
}
pub fn energy_wh(watts: f64, seconds: f64) -> f64 { watts*seconds/3600.0 }
pub fn cost_idr(tokens: u32, idr_per_1k_tokens: f64, wh: f64, idr_per_kwh: f64) -> f64 {
    tokens as f64/1000.0*idr_per_1k_tokens + wh/1000.0*idr_per_kwh
}
#[derive(Default)]
pub struct OfflineQueue { items: Vec<String>, seen: Vec<String> }
impl OfflineQueue {
    pub fn push(&mut self, id: &str) -> bool {
        if self.seen.iter().any(|x|x==id) {return false;}
        self.seen.push(id.to_string()); self.items.push(id.to_string()); true
    }
    pub fn sync(&mut self, online: bool) -> Vec<String> {
        if !online {return vec![];}
        std::mem::take(&mut self.items)
    }
    pub fn pending(&self) -> usize { self.items.len() }
}
/// Bill of materials target per generation: published, must go down.
pub fn bom_target_idr(generation: u32) -> u64 {
    match generation { 0=>500_000, 1=>350_000, 2=>250_000, 3=>180_000, _=>120_000 }
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn used_phone_ready_and_free(){let d=Device::used_phone();assert!(d.ready());assert_eq!(d.hardware_cost_idr(),0);}
    #[test] fn tiny_device_not_ready(){assert!(!Device{ram_mb:512,disk_mb:4096,watts:5.0,owned:true}.ready());}
    #[test] fn saver_budget_caps_tokens(){assert!(Budget::saver().allows(2000,0.1));assert!(!Budget::saver().allows(2001,0.01));}
    #[test] fn saver_drops_optional_not_essential(){let (t,full)=Budget::saver().plan(1500,1000);assert_eq!(t,1500);assert!(!full);}
    #[test] fn energy_math(){assert!((energy_wh(5.0,3600.0)-5.0).abs()<1e-9);}
    #[test] fn cost_estimate_small(){let c=cost_idr(2000,15.0,energy_wh(5.0,60.0),1500.0);assert!(c<31.0);}
    #[test] fn offline_queue_waits(){let mut q=OfflineQueue::default();q.push("a");assert!(q.sync(false).is_empty());assert_eq!(q.pending(),1);}
    #[test] fn offline_queue_syncs_in_order(){let mut q=OfflineQueue::default();q.push("a");q.push("b");assert_eq!(q.sync(true),vec!["a","b"]);assert_eq!(q.pending(),0);}
    #[test] fn queue_anti_duplicate(){let mut q=OfflineQueue::default();assert!(q.push("a"));assert!(!q.push("a"));}
    #[test] fn bom_target_falls_each_generation(){for g in 0..4{assert!(bom_target_idr(g)>bom_target_idr(g+1));}}
}
