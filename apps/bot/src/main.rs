mod gateway;

use crate::gateway::{bootstrap_gateway, BootstrapResult};
use tjarvis_telemetry::{init_component, Component};

fn main() {
    let telemetry = init_component(Component::Bot);
    telemetry.emit_bootstrap_started();

    let bootstrap: BootstrapResult = bootstrap_gateway();
    println!("{}", bootstrap.summary());
    println!("sample_dispatch_event={}", bootstrap.sample_dispatch_event);

    telemetry.emit_bootstrap_completed();
}
