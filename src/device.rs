use crate::prelude::*;
use flagset::{flags, FlagSet};
use std::collections::VecDeque;

#[derive(Debug)]
enum NetDeviceType {
    Dummy,
    Loopback,
    Ethernet,
}

flags! {
pub enum Flag :u8 {
    Up,
    Loopback,
    Broadcast,
    P2P,
    NeedArp,
}
}

const NET_DEVICE_ADDR_LEN: usize = 16;

#[derive(Debug)]
pub struct NetDevice {
    index: u32,
    name: String,
    device_type: NetDeviceType,
    mtu: u16,
    flags: FlagSet<Flag>,
    heln: u16,
    alen: u16,
    addr: [u8; NET_DEVICE_ADDR_LEN],
    broadcast: [u8; NET_DEVICE_ADDR_LEN],
}

impl NetDevice {
    #[instrument]
    pub fn open(&mut self) -> Result<()> {
        ensure!(
            !self.flags.contains(Flag::Up),
            "already opend: {}",
            self.name
        );
        self.flags |= Flag::Up;
        Ok(())
    }

    #[instrument]
    pub fn close(&mut self) -> Result<()> {
        ensure!(
            self.flags.contains(Flag::Up),
            "already closed: {}",
            self.name
        );
        self.flags ^= Flag::Up;
        Ok(())
    }

    #[instrument]
    pub fn output(&self, proto: Protocol, data: &[u8], addr: MacAddr) -> Result<()> {
        ensure!(self.flags.contains(Flag::Up), "not opend");
        ensure!(
            self.mtu as usize >= data.len(),
            "too long: dev={}, protocol={:?}, len={}",
            self.name,
            proto,
            data.len()
        );
        debug!(
            "dev={}, protocol={:?}, len={}",
            self.name,
            proto,
            data.len()
        );
        Ok(())
    }

    pub fn check(&self, flag: Flag) -> bool {
        self.flags.contains(flag)
    }
}

#[derive(Debug)]
pub enum Protocol {
    Ip,
}

#[derive(Debug)]
pub struct MacAddr {}

#[derive(Debug, derive_more::IntoIterator)]
pub struct NetDeviceStore {
    #[into_iterator(owned, ref, ref_mut)]
    pub devices: VecDeque<NetDevice>,
    next_index: u32,
}

impl NetDeviceStore {
    pub fn new() -> Self {
        Self {
            devices: VecDeque::new(),
            next_index: 0,
        }
    }

    #[instrument]
    pub fn register(&mut self, mut dev: NetDevice) {
        self.next_index += 1;
        info!(dev = dev.name);
        dev.name = format!("{}{}", dev.name, self.next_index);
        self.devices.push_front(dev);
        info!("success");
    }

    #[instrument]
    pub fn init(&mut self) -> Result<()> {
        info!("initialize...");
        Ok(())
    }

    #[instrument]
    pub fn dummy_init(&mut self) -> Result<()> {
        let dev = NetDevice {
            index: 0,
            name: String::from("dummy"),
            device_type: NetDeviceType::Dummy,
            mtu: 128,
            flags: FlagSet::<Flag>::new(0).unwrap(),
            heln: 0,
            alen: 0,
            addr: std::array::from_fn(|i| i as u8),
            broadcast: std::array::from_fn(|i| i as u8),
        };
        self.register(dev);
        Ok(())
    }

    #[instrument]
    pub fn run(&mut self) -> Result<()> {
        info!("startup...");
        for dev in &mut self.devices {
            dev.open().context("Failed to open")?;
        }
        Ok(())
    }

    #[instrument]
    pub fn shutdown(&mut self) -> Result<()> {
        info!("shutting down...");
        for dev in &mut self.devices {
            dev.close().context("Failed to shutdown")?;
        }
        Ok(())
    }
}
