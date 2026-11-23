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
enum Flag :u8 {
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
}

impl NetDevice {
    #[instrument]
    pub fn open(&mut self) -> Result<()> {
        info!(self.name);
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
        info!(self.name);
        ensure!(
            self.flags.contains(Flag::Up),
            "already closed: {}",
            self.name
        );
        self.flags ^= Flag::Up;
        Ok(())
    }

    #[instrument]
    pub fn output(&self, prot: Protocol, data: &[u8], addr: MacAddr) -> Result<()> {
        ensure!(self.flags.contains(Flag::Up), "not opend");
        println!("{data:?}");
        Ok(())
    }
}

#[derive(Debug)]
enum Protocol {
    Ip,
}

#[derive(Debug)]
struct MacAddr {}

#[derive(Debug, derive_more::IntoIterator)]
pub struct NetDeviceStore {
    #[into_iterator(owned, ref, ref_mut)]
    devices: VecDeque<NetDevice>,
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
}
