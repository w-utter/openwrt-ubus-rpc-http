use crate::request::{self, Request};
use crate::response::{NamedObject, NamedObjects, Response, ResponseError};
const SUBSYSTEM: &'static str = "luci-rpc";

// https://github.com/openwrt/luci/blob/6cb0bebf5f9a07fce7e9c817550050f5ce135500/libs/rpcd-mod-luci/src/luci.c#L630C1-L631C1

#[derive(serde::Deserialize, Debug)]
pub struct IpAddr<A> {
    pub address: A,
    pub netmask: A,
    pub remote: Option<A>,
    pub broadcast: Option<A>,
}

#[derive(Debug)]
pub struct NetworkDevice {
    pub name: String,
    // only Some(..) if bridge field is true
    pub bridge: Option<Bridge>,
    pub master: Option<String>,
    pub wireless: bool,
    pub up: bool,
    pub mtu: Option<u32>,
    pub qlen: Option<u32>,
    pub devtype: String,
    pub ipaddrs: Option<Vec<IpAddr<std::net::Ipv4Addr>>>,
    pub ip6addrs: Option<Vec<IpAddr<std::net::Ipv6Addr>>>,
    pub mac: Option<String>,
    pub r#type: u32,
    pub ifindex: u32,
    pub parent: Option<String>,
    pub stats: Stats,
    pub flags: Flags,
    pub link: Link,
}

#[derive(Debug)]
pub struct Bridge {
    pub ports: Vec<String>,
    pub id: String,
    pub stp: bool,
}

impl<'de> serde::Deserialize<'de> for NetworkDevice {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        #[derive(Default)]
        struct RawBridge {
            ports: Option<Vec<String>>,
            id: Option<String>,
            stp: Option<bool>,
        }

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = NetworkDevice;
            fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                formatter.write_str("NetworkDevice")
            }

            fn visit_map<V: serde::de::MapAccess<'de>>(
                self,
                mut map: V,
            ) -> Result<Self::Value, V::Error> {
                let mut name = None;
                let mut master = None;
                let mut wireless = None;
                let mut up = None;
                let mut mtu = None;
                let mut qlen = None;
                let mut devtype = None;
                let mut ipaddrs = None;
                let mut ip6addrs = None;
                let mut mac = None;
                let mut r#type = None;
                let mut ifindex = None;
                let mut parent = None;
                let mut stats = None;
                let mut flags = None;
                let mut link = None;

                let mut bridge = None;
                let mut is_bridge = false;

                fn add_field<'a, M: serde::de::MapAccess<'a>>(
                    up: &mut Option<RawBridge>,
                    f: impl FnOnce(&mut RawBridge) -> Result<(), M::Error>,
                ) -> Result<(), M::Error> {
                    match up.as_mut() {
                        Some(info) => f(info),
                        None => {
                            let mut info = Default::default();
                            f(&mut info)?;
                            *up = Some(info);
                            Ok(())
                        }
                    }
                }

                while let Some(key) = map.next_key::<&str>()? {
                    match key {
                        // start optional bridge
                        "bridge" => is_bridge = map.next_value()?,
                        "ports" => add_field::<V>(&mut bridge, |bridge| {
                            Ok(bridge.ports = Some(map.next_value()?))
                        })?,
                        "id" => add_field::<V>(&mut bridge, |bridge| {
                            Ok(bridge.id = Some(map.next_value()?))
                        })?,
                        "stp" => add_field::<V>(&mut bridge, |bridge| {
                            Ok(bridge.stp = Some(map.next_value()?))
                        })?,
                        // end optional up
                        "master" => master = Some(map.next_value()?),
                        "wireless" => wireless = Some(map.next_value()?),
                        "up" => up = Some(map.next_value()?),
                        "mtu" => mtu = Some(map.next_value()?),
                        "qlen" => qlen = Some(map.next_value()?),
                        "ipaddrs" => ipaddrs = Some(map.next_value()?),
                        "ip6addrs" => ip6addrs = Some(map.next_value()?),
                        "mac" => mac = Some(map.next_value()?),
                        "type" => r#type = Some(map.next_value()?),
                        "ifindex" => ifindex = Some(map.next_value()?),
                        "parent" => parent = Some(map.next_value()?),
                        "stats" => stats = Some(map.next_value()?),
                        "flags" => flags = Some(map.next_value()?),
                        "link" => link = Some(map.next_value().unwrap()),
                        "name" => name = Some(map.next_value()?),
                        "devtype" => devtype = Some(map.next_value()?),

                        field => return Err(serde::de::Error::unknown_field(field, &[])),
                    }
                }

                if is_bridge && bridge.is_none() || !is_bridge && bridge.is_some() {
                    return Err(serde::de::Error::custom("invalid device Bridge state"));
                }

                let bridge = match bridge {
                    None => None,
                    Some(RawBridge {
                        ports: Some(ports),
                        id: Some(id),
                        stp: Some(stp),
                    }) => Some(Bridge { ports, id, stp }),
                    _ => return Err(serde::de::Error::missing_field("one of them (Bridge)")),
                };

                let (
                    Some(name),
                    Some(wireless),
                    Some(up),
                    Some(devtype),
                    Some(r#type),
                    Some(ifindex),
                    Some(stats),
                    Some(flags),
                    Some(link),
                ) = (
                    name, wireless, up, devtype, r#type, ifindex, stats, flags, link,
                )
                else {
                    return Err(serde::de::Error::missing_field(
                        "one of them (NetworkDevice)",
                    ));
                };

                Ok(NetworkDevice {
                    name,
                    bridge,
                    master,
                    wireless,
                    up,
                    mtu,
                    qlen,
                    devtype,
                    ipaddrs,
                    ip6addrs,
                    mac,
                    r#type,
                    ifindex,
                    parent,
                    stats,
                    flags,
                    link,
                })
            }
        }
        deserializer.deserialize_map(Visitor)
    }
}

#[derive(serde::Deserialize, Debug)]
pub struct Stats {
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub tx_errors: u64,
    pub rx_errors: u64,
    pub tx_packets: u64,
    pub rx_packets: u64,
    pub multicast: u64,
    pub collisions: u64,
    pub rx_dropped: u64,
    pub tx_dropped: u64,
}

#[derive(serde::Deserialize, Debug)]
pub struct Flags {
    pub up: bool,
    pub broadcast: bool,
    pub promisc: bool,
    pub loopback: bool,
    pub noarp: bool,
    pub multicast: bool,
    pub pointtopoint: bool,
}

#[derive(serde::Deserialize, Debug)]
pub struct Link {
    pub speed: Option<i32>,
    pub duplex: Option<String>,
    pub carrier: bool,
    pub changes: u32,
    pub up_count: u32,
    pub down_count: u32,
}

pub struct NetworkDevices;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for NetworkDevices {
    type Output = Vec<NetworkDevice>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, NamedObjects<NetworkDevice>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.inner.into_iter().map(|obj| obj.inner).collect::<_>()),
        )
    }
}

request::request!(
    LuciNetworkDevices {},
    Request::CALL,
    SUBSYSTEM,
    "getNetworkDevices",
    NetworkDevices
);

#[derive(serde::Deserialize, Debug)]
#[serde(transparent)]
pub struct BitArray {
    //FIXME: this most likely has a better type
    pub inner: Vec<serde_json::Value>,
}

#[derive(Debug)]
pub struct WirelessDevice {
    pub name: String,
    pub up: bool,
    pub pending: bool,
    pub autostart: bool,
    pub disabled: bool,
    pub retry_setup_failed: bool,
    pub config: serde_json::Value,
    pub interfaces: Vec<crate::network::WirelessInterface>,
    pub iwinfo: IwInfo,
}

#[derive(Debug, serde::Deserialize)]
struct UnnamedWirelessDevice {
    up: bool,
    pending: bool,
    autostart: bool,
    disabled: bool,
    retry_setup_failed: bool,
    config: serde_json::Value,
    interfaces: Vec<crate::network::WirelessInterface>,
    iwinfo: UnnamedIwInfo,
}

#[derive(Debug, serde::Deserialize)]
pub struct UnnamedIwInfo {
    signal: Option<u32>,
    noise: Option<u32>,
    channel: Option<u32>,
    country: Option<String>,
    phy: Option<String>,
    txpower: Option<u32>,
    txpower_offset: Option<u32>,
    frequency: Option<u32>,
    frequency_offset: Option<u32>,
    hwmodes: Option<BitArray>,
    hwmodes_text: Option<String>,
    htmodes: Option<BitArray>,
    hardware: Option<Hardware>,

    quality: Option<u32>,
    quality_max: Option<u32>,
    bitrate: Option<u32>,
    mode: Option<String>,
    ssid: Option<String>,
    bssid: Option<String>,
    encryption: Option<OptionalEncryption>,
}

#[derive(Debug)]
pub struct IwInfo {
    pub signal: Option<u32>,
    pub noise: Option<u32>,
    pub channel: Option<u32>,
    pub country: Option<String>,
    pub phy: Option<String>,
    pub txpower: Option<u32>,
    pub txpower_offset: Option<u32>,
    pub frequency: Option<u32>,
    pub frequency_offset: Option<u32>,
    pub hwmodes: Option<BitArray>,
    pub hwmodes_text: Option<String>,
    pub htmodes: Option<BitArray>,
    pub hardware: Option<Hardware>,

    pub quality: Option<u32>,
    pub quality_max: Option<u32>,
    pub bitrate: Option<u32>,
    pub mode: Option<String>,
    pub ssid: Option<String>,
    pub bssid: Option<String>,
    pub encryption: Option<Encryption>,
}

crate::response!(HardwareIds {
    vendor_id: u32,
    device_id: u32,
    subsystem_vendor_id: u32,
    subsystem_device_id: u32
});

#[derive(serde::Deserialize, Debug)]
pub struct Hardware {
    pub id: HardwareIds,
    pub name: String,
}

#[derive(Debug)]
pub struct OptionalEncryption {
    pub enc: Option<Encryption>,
}

#[derive(Debug)]
pub struct Encryption {
    pub privacy: Privacy,
    pub ciphers: BitArray,
}

impl<'de> serde::Deserialize<'de> for OptionalEncryption {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = OptionalEncryption;
            fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                formatter.write_str("Encryption")
            }
            fn visit_map<V: serde::de::MapAccess<'de>>(
                self,
                mut map: V,
            ) -> Result<Self::Value, V::Error> {
                let mut wpa = None;
                let mut wep = None;
                let mut authentication = None;
                let mut ciphers = None;
                let mut enabled = false;

                while let Some(key) = map.next_key::<&str>()? {
                    match key {
                        "enabled" => enabled = map.next_value()?,
                        "wpa" => wpa = map.next_value()?,
                        "wep" => wep = map.next_value()?,
                        "authentication" => authentication = map.next_value()?,
                        "ciphers" => ciphers = Some(map.next_value()?),
                        field => return Err(serde::de::Error::unknown_field(field, &[])),
                    }
                }

                let privacy = match (wep, wpa, authentication) {
                    (None, None, None) => None,
                    (Some(wep), None, None) => Some(Privacy::Wep(wep)),
                    (None, Some(wpa), Some(authentication)) => Some(Privacy::Wpa {
                        wpa,
                        authentication,
                    }),
                    _ => return Err(serde::de::Error::custom("invalid encryption state")),
                };

                Ok(match (privacy, ciphers, enabled) {
                    (Some(privacy), Some(ciphers), true) => OptionalEncryption {
                        enc: Some(Encryption { privacy, ciphers }),
                    },
                    (None, None, false) => OptionalEncryption { enc: None },
                    _ => return Err(serde::de::Error::custom("invalid encryption state")),
                })
            }
        }
        deserializer.deserialize_map(Visitor)
    }
}

#[derive(serde::Deserialize, Debug)]
#[serde(untagged)]
pub enum Privacy {
    Wep(BitArray),
    Wpa {
        wpa: Vec<u32>,
        authentication: BitArray,
    },
}

pub struct WirelessDevices;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for WirelessDevices {
    type Output = Vec<WirelessDevice>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(Response::<Result::<(u16, NamedObjects::<UnnamedWirelessDevice>), ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1.inner.into_iter()
                    .map(|NamedObject {
                        name,
                        inner: UnnamedWirelessDevice {
                            up,
                            pending,
                            autostart,
                            disabled,
                            retry_setup_failed,
                            config,
                            interfaces,
                            iwinfo: UnnamedIwInfo {
                                signal,
                                noise,
                                channel,
                                country,
                                phy,
                                txpower,
                                txpower_offset,
                                frequency,
                                frequency_offset,
                                hwmodes,
                                hwmodes_text,
                                htmodes,
                                hardware,

                                quality,
                                quality_max,
                                bitrate,
                                mode,
                                ssid,
                                bssid,
                                encryption,
                            },
                        }
                    }| WirelessDevice {
                        name,
                        up,
                        pending,
                        autostart,
                        disabled,
                        retry_setup_failed,
                        config,
                        interfaces,
                        iwinfo: IwInfo {
                            signal,
                            noise,
                            channel,
                            country,
                            phy,
                            txpower,
                            txpower_offset,
                            frequency,
                            frequency_offset,
                            hwmodes,
                            hwmodes_text,
                            htmodes,
                            hardware,

                            quality,
                            quality_max,
                            bitrate,
                            mode,
                            ssid,
                            bssid,
                            encryption: encryption.map(|enc| enc.enc).flatten(),
                        }
                    })
                            .collect::<_>()
            }))
    }
}

request::request!(
    LuciWirelessDevices {},
    Request::CALL,
    SUBSYSTEM,
    "getWirelessDevices",
    WirelessDevices
);

// https://github.com/openwrt/luci/blob/6cb0bebf5f9a07fce7e9c817550050f5ce135500/libs/rpcd-mod-luci/src/luci.c#L1742C1-L1742C31
#[derive(serde::Deserialize, Debug)]
struct UnnamedHostHint {
    ipaddrs: Vec<std::net::Ipv4Addr>,
    ip6addrs: Vec<std::net::Ipv6Addr>,
    name: Option<String>,
}

#[derive(Debug)]
pub struct HostHint {
    // FIXME: this should eventually be a 6 byte MAC addr instead
    pub mac: String,
    pub ipaddrs: Vec<std::net::Ipv4Addr>,
    pub ip6addrs: Vec<std::net::Ipv6Addr>,
    pub name: Option<String>,
}

pub struct HostHints;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for HostHints {
    type Output = Vec<HostHint>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(Response::<Result::<(u16, NamedObjects::<UnnamedHostHint>), ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1.inner.into_iter()
                    .map(|NamedObject {
                        name: mac,
                        inner: UnnamedHostHint {
                            name,
                            ipaddrs,
                            ip6addrs,
                        }
                    }| HostHint {
                        mac,
                        name,
                        ipaddrs,
                        ip6addrs,
                    })
                            .collect::<_>()
            }))
    }
}

request::request!(
    LuciHostHints {},
    Request::CALL,
    SUBSYSTEM,
    "getHostHints",
    HostHints
);

#[derive(Debug, serde::Deserialize)]
pub struct DuidHint {
    pub duid: String,
    pub iaid: Option<String>,
    pub hostname: Option<String>,
    pub macaddr: Option<String>,
    pub ip6addrs: Vec<std::net::Ipv6Addr>,
}

pub struct DuidHints;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for DuidHints {
    type Output = Vec<DuidHint>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, Vec<DuidHint>), ResponseError>, I>::deserialize(deserializer)?
                .map(|objs| objs.1.into()),
        )
    }
}

request::request!(
    LuciDuidHints {},
    Request::CALL,
    SUBSYSTEM,
    "getDUIDHints",
    DuidHints
);

#[derive(serde::Deserialize, Debug)]
pub struct Board {
    pub model: BoardModel,
    pub network: Option<BoardNetworks>,
    #[serde(flatten)]
    pub other: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct BoardModel {
    pub name: String,
    pub id: String,
    #[serde(flatten)]
    pub other: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct BoardNetworks {
    pub lan: Option<BoardNetwork>,
    pub wan: Option<BoardNetwork>,
    #[serde(flatten)]
    pub other: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct BoardNetwork {
    pub device: Option<String>,
    pub ports: Option<Vec<String>>,
    pub protocol: Option<String>,
    #[serde(flatten)]
    pub other: std::collections::HashMap<String, serde_json::Value>,
}

pub struct B;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for B {
    type Output = Board;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, Board), ResponseError>, I>::deserialize(deserializer)?
                .map(|objs| objs.1),
        )
    }
}

request::request!(LuciBoard {}, Request::CALL, SUBSYSTEM, "getBoardJSON", B);

#[derive(serde::Deserialize, Debug)]
pub struct DHCPLeaseV4 {
    pub expires: u32,
    pub hostname: Option<String>,
    pub macaddr: Option<String>,
    pub duid: Option<String>,
    pub iaid: Option<String>,
    pub ipaddr: std::net::Ipv4Addr,
}

#[derive(serde::Deserialize, Debug)]
pub struct RawDHCPLeaseV6 {
    expires: u32,
    hostname: Option<String>,
    macaddr: Option<String>,
    duid: Option<String>,
    iaid: Option<String>,
    ip6addr: std::net::Ipv6Addr,
    ip6addrs: Vec<Ip6Addr>,
}

#[derive(Debug)]
pub struct DHCPLeaseV6 {
    pub expires: u32,
    pub hostname: Option<String>,
    pub macaddr: Option<String>,
    pub duid: Option<String>,
    pub iaid: Option<String>,
    pub ip6addr: std::net::Ipv6Addr,
    pub ip6addrs: Vec<crate::network::IpAddr<std::net::Ipv6Addr>>,
}

impl From<RawDHCPLeaseV6> for DHCPLeaseV6 {
    fn from(f: RawDHCPLeaseV6) -> DHCPLeaseV6 {
        let RawDHCPLeaseV6 {
            expires,
            hostname,
            macaddr,
            duid,
            iaid,
            ip6addr,
            ip6addrs,
        } = f;

        let ip6addrs = ip6addrs.into_iter().map(|addr| addr.inner).collect();

        DHCPLeaseV6 {
            expires,
            hostname,
            macaddr,
            duid,
            iaid,
            ip6addr,
            ip6addrs,
        }
    }
}

#[derive(serde::Deserialize, Debug)]
#[serde(transparent)]
struct Ip6Addr {
    #[serde(
        deserialize_with = "crate::network::IpAddr::<std::net::Ipv6Addr>::deserialize_source_ip"
    )]
    inner: crate::network::IpAddr<std::net::Ipv6Addr>,
}

#[derive(Debug, serde::Deserialize)]
pub struct RawDHCPLeases {
    dhcp_leases: Vec<DHCPLeaseV4>,
    dhcp6_leases: Vec<RawDHCPLeaseV6>,
}

pub struct Leases;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for Leases {
    type Output = DHCPLeases;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, RawDHCPLeases), ResponseError>, I>::deserialize(deserializer)?
                .map(|objs| objs.1.into()),
        )
    }
}

#[derive(Debug)]
pub struct DHCPLeases {
    pub dhcp_leases: Vec<DHCPLeaseV4>,
    pub dhcp6_leases: Vec<DHCPLeaseV6>,
}

impl From<RawDHCPLeases> for DHCPLeases {
    fn from(f: RawDHCPLeases) -> DHCPLeases {
        let RawDHCPLeases {
            dhcp_leases,
            dhcp6_leases,
        } = f;

        DHCPLeases {
            dhcp_leases,
            dhcp6_leases: dhcp6_leases.into_iter().map(Into::into).collect(),
        }
    }
}

request::request!(LuciDhcpLeases{family: Option<u32>}, Request::CALL, SUBSYSTEM, "getDHCPLeases", Leases);
