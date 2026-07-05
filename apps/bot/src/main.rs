mod gateway;

use crate::gateway::{bootstrap_gateway, BootstrapResult};

fn main() {
    let bootstrap: BootstrapResult = bootstrap_gateway();
    println!("{}", bootstrap.summary());
    println!("sample_dispatch_event={}", bootstrap.sample_dispatch_event);
}
