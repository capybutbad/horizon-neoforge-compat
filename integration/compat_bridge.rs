// SPDX-License-Identifier: MIT
//! Companion glue for a patched Horizon client. Add the compatibility crate as
//! an explicit path/git dependency, then include this module in horizon-client.
//! This is NOT wired into the launcher or a loadable mod. Full engine compilation
//! remains required. check_bridge.py exercises this actual glue against the
//! actual patched endpoint and compatibility library without Horizon dependencies.
//! check_full.py additionally compiles it inside the real patched client library.
use crate::net::early_configuration::{
    Bridge, Factory, Failure, MAX_BODY, Reassembly, Reply, Result, SplitGrant, SplitHandler,
    Splitting,
};
use horizon_neoforge_compat::{
    codec::{Id, Phase},
    loader::Loader,
    modded::{ConnectionProtocol, Flow},
    negotiation::{Direction, Registration},
    split::{OutboundPacket, OutboundSplitter, Reassembler},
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

/// GOAL.md step 3, unit-test builds ONLY: a fresh stock NeoForge 21.1.248
/// test-profile loader per connection (`Loader::new_test_profile_stock_configuration`,
/// which exists only with the core's `test-profile` feature, enabled through the
/// client's dev-dependency). Its finish is the core's separately compiled
/// `finish_test_profile_configuration`; the production [`CompatFactory`] keeps
/// the always-refusing production finish. Scripted peers only.
#[cfg(test)]
pub struct TestPlayFactory {
    pub pack_sha256: [u8; 32],
}
#[cfg(test)]
impl Factory for TestPlayFactory {
    fn create(&self, inventory: [u8; 32]) -> Result<Box<dyn Bridge>> {
        if self.pack_sha256 == [0; 32] || inventory != self.pack_sha256 {
            return Err(Failure("inventory_mismatch"));
        }
        let loader =
            Loader::new_test_profile_stock_configuration("1.21.1", 767, "21.1.248", Vec::new())
                .map_err(|_| Failure("invalid_compatibility_registrations"))?;
        Ok(Box::new(TestPlayBridge(CompatBridge(Some(loader), None))))
    }
}
/// Delegates everything to [`CompatBridge`] except the finish.
#[cfg(test)]
struct TestPlayBridge(CompatBridge);
#[cfg(test)]
impl Bridge for TestPlayBridge {
    fn split_grant(&self) -> SplitGrant {
        self.0.split_grant()
    }
    fn receive(&mut self, channel: &str, body: &[u8]) -> Result<Vec<Reply>> {
        self.0.receive(channel, body)
    }
    fn finish(&mut self) -> Result<()> {
        let CompatBridge(loader, _) = &mut self.0;
        loader
            .as_mut()
            .ok_or(Failure("closed_compatibility_epoch"))?
            .finish_test_profile_configuration()
            .map_err(|_| Failure("compatibility_tasks_or_content_incomplete"))
    }
    fn reset(&mut self) {
        self.0.reset();
    }
}

/// GOAL.md step 3, unit-test builds ONLY: the stock NeoForge 21.1.248 server's
/// configuration bodies, transcribed from the core's pinned provenance
/// (provenance/stock-configuration-21.1.248.json) as the core's own scripted
/// stock server does. Shared by the endpoint contract tests and the engine's
/// scripted TCP peer. NOT a server capture or a live server.
#[cfg(test)]
pub(crate) mod stock_script {
    use horizon_neoforge_compat::{
        codec::{self, CommonRegister, CommonVersion, Id, Phase},
        extensible_enums::{self, ExtensibleEnumData, test_profile::stock_inventory},
        feature_flags::{self, FeatureFlagData},
        modded::{ConnectionProtocol, Flow, ModdedQuery, ModdedSetup, NetworkChannel},
    };
    use std::collections::{BTreeMap, BTreeSet};

    pub(crate) const QUERY: &str = horizon_neoforge_compat::modded::QUERY_CHANNEL;
    pub(crate) const SETUP: &str = horizon_neoforge_compat::modded::SETUP_CHANNEL;
    pub(crate) const ENUM_DATA: &str = extensible_enums::DATA_CHANNEL;
    pub(crate) const ENUM_ACK: &str = extensible_enums::ACK_CHANNEL;
    pub(crate) const FLAG_DATA: &str = feature_flags::DATA_CHANNEL;
    pub(crate) const FLAG_ACK: &str = feature_flags::ACK_CHANNEL;

    /// NetworkInitialization + GenericPacketSplitter: every stock channel, all
    /// optional, version "1". `None` flow = bidirectional.
    const STOCK_CHANNELS: &[(ConnectionProtocol, &str, Option<Flow>)] = &[
        (
            ConnectionProtocol::Configuration,
            "neoforge:config_file",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:extensible_enum_ack",
            Some(Flow::Serverbound),
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:extensible_enum_data",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:feature_flags",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:feature_flags_ack",
            Some(Flow::Serverbound),
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:frozen_registry",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:frozen_registry_sync_completed",
            None,
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:frozen_registry_sync_start",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:known_registry_data_maps",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Configuration,
            "neoforge:known_registry_data_maps_reply",
            Some(Flow::Serverbound),
        ),
        (ConnectionProtocol::Configuration, "neoforge:split", None),
        (
            ConnectionProtocol::Play,
            "neoforge:advanced_add_entity",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Play,
            "neoforge:advanced_container_set_data",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Play,
            "neoforge:advanced_open_screen",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Play,
            "neoforge:auxiliary_light_data",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Play,
            "neoforge:custom_time_packet",
            Some(Flow::Clientbound),
        ),
        (
            ConnectionProtocol::Play,
            "neoforge:registry_data_map_sync",
            Some(Flow::Clientbound),
        ),
        (ConnectionProtocol::Play, "neoforge:split", None),
        (
            ConnectionProtocol::Play,
            "neoforge:sync_attachments",
            Some(Flow::Clientbound),
        ),
    ];
    const BUILTINS: &[&str] = &[
        "c:register",
        "c:version",
        "minecraft:register",
        "minecraft:unregister",
        "neoforge:modded_network_setup_failed",
        "neoforge:network",
        "neoforge:register",
    ];

    fn id(name: &str) -> Id {
        Id::parse(name).expect("stock channel id")
    }
    fn dinner(names: &[&str]) -> Vec<u8> {
        codec::encode_dinnerbone(&names.iter().map(|name| id(name)).collect())
            .expect("stock channel list")
    }

    /// startConfiguration(): unregister, register, then the empty query. The
    /// vanilla ping(0) that follows is the host's, not a payload.
    pub(crate) fn opening() -> Vec<(&'static str, Vec<u8>)> {
        vec![
            (
                "minecraft:unregister",
                dinner(&[
                    "minecraft:register",
                    "minecraft:unregister",
                    "neoforge:split",
                ]),
            ),
            ("minecraft:register", dinner(BUILTINS)),
            (QUERY, vec![0]),
        ]
    }

    /// NetworkComponentNegotiator.negotiate against the stock table: optional
    /// client entries the server lacks are dropped; everything else must match
    /// flow and version exactly. Returns the setup body and the server's
    /// `minecraft:register` listing (builtins + negotiated configuration ids).
    pub(crate) fn setup_for(query: &[u8]) -> Result<(Vec<u8>, Vec<u8>), String> {
        let query = ModdedQuery::decode(query).map_err(|e| e.to_string())?;
        let mut setup = ModdedSetup::default();
        let mut listening: BTreeSet<Id> = BUILTINS.iter().map(|name| id(name)).collect();
        for protocol in [ConnectionProtocol::Configuration, ConnectionProtocol::Play] {
            let server: BTreeMap<Id, Option<Flow>> = STOCK_CHANNELS
                .iter()
                .filter(|(p, _, _)| *p == protocol)
                .map(|(_, name, flow)| (id(name), *flow))
                .collect();
            let mut chosen = BTreeMap::new();
            for (cid, component) in query.phases.get(&protocol).into_iter().flatten() {
                match server.get(cid) {
                    None if component.optional => {}
                    None => return Err(format!("client-only required {cid}")),
                    Some(flow) if *flow != component.flow || component.version != "1" => {
                        return Err(format!("flow/version mismatch {cid}"));
                    }
                    Some(_) => {
                        if protocol == ConnectionProtocol::Configuration {
                            listening.insert(cid.clone());
                        }
                        chosen.insert(
                            cid.clone(),
                            NetworkChannel {
                                id: cid.clone(),
                                chosen_version: "1".into(),
                            },
                        );
                    }
                }
            }
            if !chosen.is_empty() {
                setup.phases.insert(protocol, chosen);
            }
        }
        let setup = setup.encode().map_err(|e| e.to_string())?;
        let listening = codec::encode_dinnerbone(&listening).map_err(|e| e.to_string())?;
        Ok((setup, listening))
    }

    /// CommonVersionTask, CommonRegisterTask (getCommonPlayChannels(SERVERBOUND):
    /// `neoforge:split`), CheckExtensibleEnums (the stock inventory, unextended)
    /// and CheckFeatureFlags (stock: no modded flags), each with the channel
    /// the client must answer on. Brand and the vanilla tasks are the host's.
    pub(crate) fn tasks() -> Vec<(&'static str, Vec<u8>, &'static str)> {
        vec![
            (
                "c:version",
                CommonVersion { versions: vec![1] }.encode().unwrap(),
                "c:version",
            ),
            (
                "c:register",
                CommonRegister {
                    version: 1,
                    phase: Phase::Play,
                    channels: BTreeSet::from([id("neoforge:split")]),
                }
                .encode()
                .unwrap(),
                "c:register",
            ),
            (
                ENUM_DATA,
                ExtensibleEnumData {
                    entries: stock_inventory(),
                }
                .encode()
                .unwrap(),
                ENUM_ACK,
            ),
            (
                FLAG_DATA,
                FeatureFlagData {
                    modded_flags: BTreeSet::new(),
                }
                .encode()
                .unwrap(),
                FLAG_ACK,
            ),
        ]
    }
}

/// The host's installed split handler, backed by the compatibility crate's
/// bounded split codec in both directions. Installing it on a profile
/// authorises nothing by itself: the engine uses it only while the epoch's
/// negotiated grant covers the direction. Not installed by default.
pub struct CompatSplitHandler;
impl SplitHandler for CompatSplitHandler {
    fn reassembler(&self) -> Box<dyn Reassembly> {
        Box::new(CompatReassembly(Reassembler::new()))
    }
    fn splitter(&self) -> Option<Box<dyn Splitting>> {
        Some(Box::new(CompatSplitter))
    }
}
struct CompatReassembly(Reassembler);
impl Reassembly for CompatReassembly {
    fn receive(
        &mut self,
        body: &[u8],
        now_ms: u64,
    ) -> std::result::Result<Option<Vec<u8>>, String> {
        self.0.receive(body, now_ms).map_err(|e| e.to_string())
    }
    fn check_deadline(&mut self, now_ms: u64) -> std::result::Result<(), String> {
        self.0.check_deadline(now_ms).map_err(|e| e.to_string())
    }
    fn close(&mut self) {
        self.0.close();
    }
    fn pending(&self) -> bool {
        self.0.pending()
    }
}
struct CompatSplitter;
impl Splitting for CompatSplitter {
    /// Serverbound configuration originals only, split at the serverbound
    /// payload-body limit. An original that fits is never split here.
    fn encode(&self, original: &[u8]) -> std::result::Result<Vec<Vec<u8>>, String> {
        let splitter =
            OutboundSplitter::new(Flow::Serverbound, ConnectionProtocol::Configuration, MAX_BODY)
                .map_err(|e| e.to_string())?;
        match splitter.encode(original).map_err(|e| e.to_string())? {
            OutboundPacket::Split(parts) => Ok(parts),
            OutboundPacket::Unsplit(_) => Err("original_fits_unsplit".into()),
        }
    }
}

#[cfg(test)]
#[path = "bridge_contract_tests.rs"]
mod tests;
