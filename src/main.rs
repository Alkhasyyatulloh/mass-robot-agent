
use mass_robot_agent::*;
fn main() {
    let d = Device::used_phone();
    let b = Budget::saver();
    let wh = energy_wh(d.watts, 60.0);
    println!("device ready: {} hardware cost: Rp{}", d.ready(), d.hardware_cost_idr());
    println!("saver budget: {} tokens, allows 2000: {}", b.max_tokens, b.allows(2000, wh));
    println!("task energy: {:.4} Wh", wh);
    println!("task cost estimate: Rp{:.2}", cost_idr(2000, 15.0, wh, 1500.0));
    let mut q = OfflineQueue::default();
    q.push("task-1"); q.push("task-1");
    println!("offline pending: {}", q.pending());
    println!("synced: {:?}", q.sync(true));
    println!("bom target gen0: Rp{} gen4: Rp{}", bom_target_idr(0), bom_target_idr(4));
    println!("mass robot agent ok");
}
