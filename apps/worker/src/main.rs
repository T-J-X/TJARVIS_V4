mod repository_boundary;

fn main() {
    use tjarvis_telemetry::{init_component, Component};

    let telemetry = init_component(Component::Worker);
    telemetry.emit_bootstrap_started();

    println!("tjarvis-worker runtime-config-compiler scaffold");

    telemetry.emit_bootstrap_completed();
}
