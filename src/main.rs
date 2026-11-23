use device::{NetDevice, NetDeviceStore};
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
    setup(&mut store, running.clone()).context("setup failure")?;
    app_main(running.clone()).context("app_main failure")?;
    cleanup(&mut store).context("cleanup failure")?;

    Ok(())
}

#[instrument]
fn setup(store: &mut NetDeviceStore, r: Arc<AtomicBool>) -> Result<()> {
    debug!("press Ctrl+C to terminate");
    ctrlc::set_handler(move || {
        info!("terminate");
        r.store(false, Ordering::SeqCst);
    })
    .context("error setting Ctrl-C handler")?;

    info!("setup protocol stack");
    net_init().context("net_init failure")?;

    net_run(store).context("net_run failure")?;
    Ok(())
}

#[instrument]
fn cleanup(store: &mut NetDeviceStore) -> Result<()> {
    info!("cleanup protocol stack...");
    net_shutdown(store).context("net_shutdown failure")?;
    Ok(())
}

#[instrument]
fn app_main(r: Arc<AtomicBool>) -> Result<()> {
    while r.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_secs(1));
    }
    Ok(())
}

#[instrument]
fn net_init() -> Result<()> {
    info!("initialize...");
    info!("success");
    Ok(())
}

#[instrument]
fn net_run(store: &mut NetDeviceStore) -> Result<()> {
    info!("startup...");
    for device in store {
        device.open().context("Failed to open")?;
    }
    Ok(())
}

#[instrument]
fn net_shutdown(store: &mut NetDeviceStore) -> Result<()> {
    info!("shutting down...");
    for device in store {
        device.close().context("Failed to close")?;
    }
    info!("success");
    Ok(())
}
