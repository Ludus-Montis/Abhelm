use abhelm_quantities::Tick;
use abhelm_sim::event_log::EventLog;

fn main() {
    let log = EventLog::new();
    if let Some(entry) = log.read(..).first_mut() {
        entry.tick = Tick(0);
    }
}
