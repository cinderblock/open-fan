//! What the service runs on when it cannot reach any hardware.
//!
//! **Not a simulation.** It reports no sensors and no channels because there are none it
//! can reach, and its name says why — which is what the inventory, the diagnostic and the
//! editor show.
//!
//! What this replaces was a simulated thermal plant, used whenever discovery came up
//! empty. It answered a hardware failure with live-looking temperatures and a "Connected"
//! status: a fault disguised as a working system, on the one question a fan controller
//! must never get wrong. It also hid a real bug for days — at boot the service can start
//! before the PawnIO driver has loaded, and every reboot quietly put the machine on the
//! simulation. The engine's rule is that a failed reading is never replaced by a default;
//! the same rule applies to the whole machine.
//!
//! The service keeps looking for hardware while this is in place (see
//! [`crate::host::watch_for_hardware`]), because the usual cause is transient.

use std::collections::BTreeMap;

use of_hal::{
    Backend, ChannelId, ChannelInfo, HalError, OutputChannel, Result, SensorId, SensorInfo,
    SensorSource,
};

/// A backend with nothing behind it, and a reason.
pub struct NoHardware {
    reason: String,
}

impl NoHardware {
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl SensorSource for NoHardware {
    fn sensors(&self) -> Result<Vec<SensorInfo>> {
        Ok(Vec::new())
    }

    /// No sensors, so no readings. Deliberately not an error: an error every tick would
    /// log a fault many times a second for a condition already reported once, plainly,
    /// in the backend's name.
    fn read_all(&mut self) -> Result<BTreeMap<SensorId, f64>> {
        Ok(BTreeMap::new())
    }
}

impl OutputChannel for NoHardware {
    fn channels(&self) -> Result<Vec<ChannelInfo>> {
        Ok(Vec::new())
    }

    fn acquire(&mut self, channel: &ChannelId) -> Result<()> {
        Err(HalError::UnknownChannel(channel.clone()))
    }

    fn set_duty(&mut self, channel: &ChannelId, _percent: f64) -> Result<()> {
        Err(HalError::UnknownChannel(channel.clone()))
    }

    fn release(&mut self, channel: &ChannelId) -> Result<()> {
        Err(HalError::UnknownChannel(channel.clone()))
    }

    /// Nothing is held, so nothing can be stranded.
    fn can_restore_firmware_control(&self) -> bool {
        true
    }
}

impl Backend for NoHardware {
    fn name(&self) -> String {
        format!("No hardware — {}", self.reason)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reports_nothing_rather_than_something_plausible() {
        let mut backend = NoHardware::new("the PawnIO driver is not loaded yet");
        assert!(backend.sensors().unwrap().is_empty());
        assert!(backend.read_all().unwrap().is_empty());
        assert!(backend.channels().unwrap().is_empty());
    }

    #[test]
    fn it_refuses_to_drive_anything() {
        let mut backend = NoHardware::new("x");
        let channel: ChannelId = "nct6798d/pwm/1".into();
        assert!(backend.acquire(&channel).is_err());
        assert!(backend.set_duty(&channel, 50.0).is_err());
    }

    #[test]
    fn its_name_says_why_there_is_no_hardware() {
        // The name is what the diagnostic and the editor show, so the reason has to be in
        // it — "No hardware" on its own would send somebody looking without a lead.
        let name = NoHardware::new("the PawnIO driver is not loaded yet").name();
        assert!(name.starts_with("No hardware"), "{name}");
        assert!(name.contains("PawnIO driver is not loaded yet"), "{name}");
    }
}
