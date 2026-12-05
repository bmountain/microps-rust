use device::{MacAddr, NetDevice, NetDeviceStore, Protocol};
use prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tracing_subscriber::EnvFilter;

mod device;
mod prelude;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_writer(std::io::stderr)
        .init();

    let running = Arc::new(AtomicBool::new(true));
    let mut store = device::NetDeviceStore::new();

    setup(running.clone()).context("setup failure")?;
    store.dummy_init()?;
    store.run()?;
    app_main(&mut store, running.clone()).context("app_main failure")?;
    store.shutdown()?;

    Ok(())
}

#[instrument]
fn app_main(store: &mut NetDeviceStore, r: Arc<AtomicBool>) -> Result<()> {
    let dev = store.devices.front().unwrap();
    while r.load(Ordering::SeqCst) {
        if let Err(_) = dev.output(Protocol::Ip, &[0, 1, 2], MacAddr {}) {
            break;
        };
        thread::sleep(Duration::from_secs(1));
    }
    Ok(())
}

#[instrument]
fn setup(r: Arc<AtomicBool>) -> Result<()> {
    debug!("press Ctrl+C to terminate");
    ctrlc::set_handler(move || {
        info!("terminate");
        r.store(false, Ordering::SeqCst);
    })
    .context("error setting Ctrl-C handler")?;

    Ok(())
}
