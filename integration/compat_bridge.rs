// SPDX-License-Identifier: MIT
//! Companion glue for a patched Horizon client. Add the compatibility crate as
//! an explicit path/git dependency, then include this module in horizon-client.
//! This is NOT wired into the launcher or a loadable mod. Full engine compilation
//! remains required. check_bridge.py exercises this actual glue against the
//! actual patched endpoint and compatibility library without Horizon dependencies.
//! check_full.py additionally compiles it inside the real patched client library.
use crate::net::early_configuration::{Bridge, Factory, Failure, Reply, Result, SplitGrant};
use horizon_neoforge_compat::{
    codec::{Id, Phase},
    loader::Loader,
    negotiation::{Direction, Registration},
};

const SPLIT_CHANNEL: &str = "neoforge:split";

/// Constructs fresh handler state for each connection. This version only accepts
/// stateless body callbacks; no stateful required mod/task adapters are supplied.
pub struct CompatFactory {
    pub pack_sha256: [u8; 32],
    pub registrations: fn() -> Vec<Registration>,
}
impl Factory for CompatFactory {
    fn create(&self, inventory: [u8; 32]) -> Result<Box<dyn Bridge>> {
        if self.pack_sha256 == [0; 32] || inventory != self.pack_sha256 {
            return Err(Failure("inventory_mismatch"));
        }
        let registrations = (self.registrations)();
        // The direction the host registered (with real handlers) for the
        // configuration split channel, if any. Default registrations have none.
        let split = registrations
            .iter()
            .find(|r| r.phase == Phase::Configuration && r.id.as_str() == SPLIT_CHANNEL)
            .map(|r| r.direction);
        let loader = Loader::new("1.21.1", 767, "21.1.248", registrations)
            .map_err(|_| Failure("invalid_compatibility_registrations"))?;
        Ok(Box::new(CompatBridge(Some(loader), split)))
    }
}
struct CompatBridge(Option<Loader>, Option<Direction>);
impl Bridge for CompatBridge {
    /// Granted only while the server's selected setup accepted the host's own
    /// handler-backed configuration split registration in this live epoch.
    /// Failure, close and reset clear the loader's accepted set.
    fn split_grant(&self) -> SplitGrant {
        let (Some(loader), Some(direction)) = (self.0.as_ref(), self.1) else {
            return SplitGrant::None;
        };
        let Ok(id) = Id::parse(SPLIT_CHANNEL) else {
            return SplitGrant::None;
        };
        if !loader.accepted().contains(&(Phase::Configuration, id)) {
            return SplitGrant::None;
        }
        match direction {
            Direction::Clientbound => SplitGrant::Clientbound,
            Direction::Serverbound => SplitGrant::Serverbound,
            Direction::Bidirectional => SplitGrant::Bidirectional,
        }
    }
    fn receive(&mut self, channel: &str, body: &[u8]) -> Result<Vec<Reply>> {
        let loader = self
            .0
            .as_mut()
            .ok_or(Failure("closed_compatibility_epoch"))?;
        loader
            .receive(channel, body)
            .map(|out| {
                out.into_iter()
                    .map(|reply| Reply {
                        channel: reply.channel.to_string(),
                        body: reply.body,
                    })
                    .collect()
            })
            .map_err(|_| Failure("compatibility_payload_rejected"))
    }
    fn finish(&mut self) -> Result<()> {
        self.0
            .as_mut()
            .ok_or(Failure("closed_compatibility_epoch"))?
            .finish_configuration()
            .map_err(|_| Failure("compatibility_tasks_or_content_incomplete"))
    }
    fn reset(&mut self) {
        if let Some(mut loader) = self.0.take() {
            loader.close();
        }
    }
}

#[cfg(test)]
#[path = "bridge_contract_tests.rs"]
mod tests;
