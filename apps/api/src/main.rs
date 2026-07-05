use tjarvis_telemetry::{init_component, Component};

fn main() {
    let telemetry = init_component(Component::Api);
    telemetry.emit_bootstrap_started();

    println!("tjarvis-api scaffold");

    telemetry.emit_bootstrap_completed();
}
