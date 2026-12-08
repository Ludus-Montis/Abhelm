use abhelm_sim::event_log::EventLog;

fn main() {
    let mut log = EventLog::new();
    log.remove(0);
}
