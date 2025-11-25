use crate::request::{self, Request};
use crate::response::{NamedObjects, NamedResponse, Response, ResponseError};
const SUBSYSTEM: &'static str = "network";
const SUBSYSTEM_DEVICE: &'static str = "network.device";
const SUBSYSTEM_WIRELESS: &'static str = "network.wireless";
const SUBSYSTEM_INTERFACE: &'static str = "network.interface";

use std::net;

//https://openwrt.org/docs/guide-developer/ubus/network

request::request!(NetworkRestart {}, Request::CALL, SUBSYSTEM, "restart");
request::request!(NetworkReload {}, Request::CALL, SUBSYSTEM, "reload");
request::request!(NetworkAddHostRoute{target: &'a str, v6: bool, interface: &'a str, exclude: bool}, Request::CALL, SUBSYSTEM, "add_host_route");

// https://github.com/openwrt/netifd/blob/master/proto.c#L587

#[derive(serde::Deserialize, Debug)]
pub struct UnnamedProtoHandler {
    pub validate: Option<serde_json::Value>,
    pub immediate: bool,
    pub no_device: bool,
    pub init_available: bool,
    pub renew_available: bool,
    pub force_link_default: bool,
    pub last_error: bool,
    pub teardown_on_l3_link_down: bool,
    pub no_task: bool,
}

pub struct ProtoHandlers;

#[derive(Debug)]
pub struct ProtoHandler {
    pub name: String,
    pub validate: Option<serde_json::Value>,
    pub immediate: bool,
    pub no_device: bool,
    pub init_available: bool,
    pub renew_available: bool,
    pub force_link_default: bool,
    pub last_error: bool,
    pub teardown_on_l3_link_down: bool,
    pub no_task: bool,
}

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for ProtoHandlers {
    type Output = Vec<ProtoHandler>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(Response::<Result::<NamedResponse::<NamedObjects::<UnnamedProtoHandler>>, ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1.inner.into_iter()
                    .map(|crate::response::NamedObject {
                            name,
                            inner: UnnamedProtoHandler {
                                validate,
                                immediate,
                                no_device,
                                init_available,
                                renew_available,
                                force_link_default,
                                last_error,
                                teardown_on_l3_link_down,
                                no_task,
                            }
                             }|
                                ProtoHandler {
                                    name,
                                    validate,
                                    immediate,
                                    no_device,
                                    init_available,
                                    renew_available,
                                    force_link_default,
                                    last_error,
                                    teardown_on_l3_link_down,
                                    no_task,
                                }
                            ).collect::<_>()
            }))
    }
}

request::request!(
    NetworkProtoHandlers {},
    Request::CALL,
    SUBSYSTEM,
    "get_proto_handlers",
    ProtoHandlers
);
request::request!(NetworkAddDynamic{name: &'a str}, Request::CALL, SUBSYSTEM, "add_dynamic");
request::request!(NetworkNetnsUpdown{jail: &'a str, start: bool}, Request::CALL, SUBSYSTEM, "netns_updown");

//TODO: network device status

request::request!(NetworkDeviceStatus{name: Option<&'a str>}, Request::CALL, SUBSYSTEM_DEVICE, "status", serde_json::Value);
request::request!(NetworkSetState{name: &'a str, defer: bool, auth_status: bool}, Request::CALL, SUBSYSTEM_DEVICE, "set_state");
request::request!(NetworkSetAlias{name: &'a str, defer: bool}, Request::CALL, SUBSYSTEM_DEVICE, "set_alias");
request::request!(
    NetworkStpInit {},
    Request::CALL,
    SUBSYSTEM_DEVICE,
    "stp_init"
);

// https://github.com/openwrt/netifd/blob/777f5942fa7d6245f6ad29daa1daecc400344d37/examples/wireless-device.uc#L573
// this is also whats used in luci-rrpc::getWirelessDevices

#[derive(Debug, serde::Deserialize)]
pub struct VLan {
    pub section: String,
    pub config: serde_json::Value,
    pub ifname: Option<String>,
}

#[derive(serde::Deserialize, Debug)]
pub struct WirelessInterface {
    pub config: serde_json::Value,
    pub section: String,
    pub ifname: Option<String>,
    pub vlans: Vec<VLan>,
    pub stations: Vec<VLan>,
}

#[derive(Debug, serde::Deserialize)]
pub struct UnnamedWirelessStatus {
    pub up: bool,
    pub pending: bool,
    pub autostart: bool,
    pub disabled: bool,
    pub retry_setup_failed: bool,
    pub config: serde_json::Value,
    pub interfaces: Vec<WirelessInterface>,
}

pub struct WirelessStatuses;

pub struct WirelessStatus {
    pub name: String,
    pub up: bool,
    pub pending: bool,
    pub autostart: bool,
    pub disabled: bool,
    pub retry_setup_failed: bool,
    pub config: serde_json::Value,
    pub interfaces: Vec<WirelessInterface>,
}

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for WirelessStatuses {
    type Output = Vec<WirelessStatus>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<NamedObjects<UnnamedWirelessStatus>, ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| {
                objs.inner
                    .into_iter()
                    .map(
                        |crate::response::NamedObject {
                             name,
                             inner:
                                 UnnamedWirelessStatus {
                                     up,
                                     pending,
                                     autostart,
                                     disabled,
                                     retry_setup_failed,
                                     config,
                                     interfaces,
                                 },
                         }| WirelessStatus {
                            name,
                            up,
                            pending,
                            autostart,
                            disabled,
                            retry_setup_failed,
                            config,
                            interfaces,
                        },
                    )
                    .collect::<_>()
            }),
        )
    }
}

request::request!(
    NetworkWirelessStatus {},
    Request::CALL,
    SUBSYSTEM_WIRELESS,
    "status",
    WirelessStatuses
);

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Update {
    Addresses,
    Routes,
    Prefixes,
    Data,
}

// https://github.com/openwrt/netifd/blob/777f5942fa7d6245f6ad29daa1daecc400344d37/ubus.c#L821

#[derive(Debug, serde::Deserialize)]
struct NamedNetworkInfos {
    interface: Vec<NetworkInfo>,
}

pub struct NetworkInfos;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for NetworkInfos {
    type Output = Vec<NetworkInfo>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;

        Ok(
            Response::<Result<(u16, NamedNetworkInfos), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|(_, infos)| infos.interface),
        )
    }
}

#[derive(Debug)]
pub struct NetworkInfo {
    pub interface: String,
    pub up: Option<UpInfo>,
    pub pending: bool,
    pub available: bool,
    pub autostart: bool,
    pub dynamic: bool,
    pub proto: Option<String>,
    pub device: Option<String>,
    pub jail: Option<String>,
    pub jail_device: Option<String>,
    pub tags: Option<String>,
    pub data: Data,
    pub errors: Option<Vec<Error>>,
}

impl<'de> serde::Deserialize<'de> for NetworkInfo {
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        #[derive(Default)]
        struct RawUpInfo {
            uptime: Option<u32>,
            l3_device: Option<String>,
            updated: Option<Vec<Update>>,
            ip4table: Option<u32>,
            ip6table: Option<u32>,
            metric: Option<u32>,
            dns_metric: Option<u32>,
            delegation: Option<bool>,
            ip6weight: Option<u32>,
            ipv4_address: Option<Vec<Addr<net::Ipv4Addr>>>,
            ipv6_address: Option<Vec<Addr<net::Ipv6Addr>>>,
            ipv6_prefix: Option<Vec<IpPrefix<net::Ipv6Addr>>>,
            ipv6_prefix_assignment: Option<Vec<PrefixAssignment<net::Ipv6Addr>>>,
            route: Option<Vec<Route<net::IpAddr>>>,
            dns_server: Option<Vec<net::IpAddr>>,
            dns_search: Option<Vec<String>>,
            neighbors: Option<Vec<Neighbor<net::IpAddr>>>,
            inactive: Option<Inactive>,
        }

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = NetworkInfo;
            fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                formatter.write_str("NamedObject")
            }

            fn visit_map<V: serde::de::MapAccess<'de>>(
                self,
                mut map: V,
            ) -> Result<Self::Value, V::Error> {
                let mut interface = None;
                let mut proto = None;
                let mut device = None;
                let mut jail = None;
                let mut jail_device = None;
                let mut tags = None;
                let mut data = None;
                let mut errors = None;
                let mut pending = None;
                let mut available = None;
                let mut autostart = None;
                let mut dynamic = None;

                let mut up = None;
                let mut is_up = false;

                fn add_field<'a, M: serde::de::MapAccess<'a>>(
                    up: &mut Option<RawUpInfo>,
                    f: impl FnOnce(&mut RawUpInfo) -> Result<(), M::Error>,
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
                        // start optional up
                        "up" => is_up = map.next_value()?,
                        "uptime" => {
                            add_field::<V>(&mut up, |up| Ok(up.uptime = Some(map.next_value()?)))?
                        }
                        "l3_device" => {
                            add_field::<V>(
                                &mut up,
                                |up| Ok(up.l3_device = Some(map.next_value()?)),
                            )?
                        }
                        "updated" => {
                            add_field::<V>(&mut up, |up| Ok(up.updated = Some(map.next_value()?)))?
                        }
                        "ip4table" => {
                            add_field::<V>(&mut up, |up| Ok(up.ip4table = Some(map.next_value()?)))?
                        }
                        "ip6table" => {
                            add_field::<V>(&mut up, |up| Ok(up.ip6table = Some(map.next_value()?)))?
                        }
                        "metric" => {
                            add_field::<V>(&mut up, |up| Ok(up.metric = Some(map.next_value()?)))?
                        }
                        "dns_metric" => add_field::<V>(&mut up, |up| {
                            Ok(up.dns_metric = Some(map.next_value()?))
                        })?,
                        "delegation" => add_field::<V>(&mut up, |up| {
                            Ok(up.delegation = Some(map.next_value()?))
                        })?,
                        "ip6weight" => {
                            add_field::<V>(
                                &mut up,
                                |up| Ok(up.ip6weight = Some(map.next_value()?)),
                            )?
                        }
                        "ipv4-address" => add_field::<V>(&mut up, |up| {
                            Ok(up.ipv4_address = Some(map.next_value()?))
                        })?,
                        "ipv6-address" => add_field::<V>(&mut up, |up| {
                            Ok(up.ipv6_address = Some(map.next_value()?))
                        })?,
                        "ipv6-prefix" => add_field::<V>(&mut up, |up| {
                            Ok(up.ipv6_prefix = Some(map.next_value()?))
                        })?,
                        "ipv6-prefix-assignment" => add_field::<V>(&mut up, |up| {
                            Ok(up.ipv6_prefix_assignment = Some(map.next_value()?))
                        })?,
                        "route" => {
                            add_field::<V>(&mut up, |up| Ok(up.route = Some(map.next_value()?)))?
                        }
                        "dns-server" => add_field::<V>(&mut up, |up| {
                            Ok(up.dns_server = Some(map.next_value()?))
                        })?,
                        "dns-search" => add_field::<V>(&mut up, |up| {
                            Ok(up.dns_search = Some(map.next_value()?))
                        })?,
                        "neighbors" => {
                            add_field::<V>(
                                &mut up,
                                |up| Ok(up.neighbors = Some(map.next_value()?)),
                            )?
                        }
                        "inactive" => {
                            add_field::<V>(&mut up, |up| Ok(up.inactive = Some(map.next_value()?)))?
                        }
                        // end optional up
                        "interface" => interface = Some(map.next_value()?),
                        "proto" => proto = Some(map.next_value()?),
                        "device" => device = Some(map.next_value()?),
                        "jail" => jail = Some(map.next_value()?),
                        "jail_device" => jail_device = Some(map.next_value()?),
                        "tags" => tags = Some(map.next_value()?),
                        "data" => data = Some(map.next_value()?),
                        "errors" => errors = Some(map.next_value()?),
                        "pending" => pending = Some(map.next_value()?),
                        "available" => available = Some(map.next_value()?),
                        "autostart" => autostart = Some(map.next_value()?),
                        "dynamic" => dynamic = Some(map.next_value()?),

                        field => return Err(serde::de::Error::unknown_field(field, &[])),
                    }
                }

                if is_up && up.is_none() || !is_up && up.is_some() {
                    return Err(serde::de::Error::custom("invalid device Up state"));
                }

                let up = match up {
                    None => None,
                    Some(RawUpInfo {
                        uptime: Some(uptime),
                        l3_device,
                        updated,
                        ip4table,
                        ip6table,
                        metric: Some(metric),
                        dns_metric: Some(dns_metric),
                        delegation: Some(delegation),
                        ip6weight,
                        ipv4_address: Some(ipv4_address),
                        ipv6_address: Some(ipv6_address),
                        ipv6_prefix: Some(ipv6_prefix),
                        ipv6_prefix_assignment: Some(ipv6_prefix_assignment),
                        route: Some(route),
                        dns_server: Some(dns_server),
                        dns_search: Some(dns_search),
                        neighbors: Some(neighbors),
                        inactive: Some(inactive),
                    }) => Some(UpInfo {
                        uptime,
                        l3_device,
                        updated,
                        ip4table,
                        ip6table,
                        metric,
                        dns_metric,
                        delegation,
                        ip6weight,
                        ipv4_address,
                        ipv6_address,
                        ipv6_prefix,
                        ipv6_prefix_assignment,
                        route,
                        dns_server,
                        dns_search,
                        neighbors,
                        inactive,
                    }),
                    _ => return Err(serde::de::Error::missing_field("one of them (UpInfo)")),
                };

                let (
                    Some(interface),
                    Some(data),
                    Some(pending),
                    Some(available),
                    Some(autostart),
                    Some(dynamic),
                ) = (interface, data, pending, available, autostart, dynamic)
                else {
                    return Err(serde::de::Error::missing_field("one of them (NetworkInfo)"));
                };

                Ok(NetworkInfo {
                    interface,
                    up,
                    proto,
                    device,
                    jail,
                    jail_device,
                    tags,
                    data,
                    errors,
                    pending,
                    available,
                    autostart,
                    dynamic,
                })
            }
        }
        deserializer.deserialize_map(Visitor)
    }
}

#[derive(serde::Deserialize, Debug)]
pub struct Addr<A> {
    pub address: A,
    pub mask: u32,
    pub ptpaddress: Option<A>,
    pub preferred: Option<u32>,
    pub valid: Option<u32>,
    pub class: Option<String>,
}

#[derive(serde::Deserialize, Debug)]
pub struct IpPrefix<A> {
    pub address: A,
    pub mask: u32,
    pub preferred: Option<u32>,
    pub valid: Option<u32>,
    pub class: String,
    pub assigned: NamedObjects<IpAddr<A>>,
}

#[derive(serde::Deserialize, Debug)]
pub struct PrefixAssignment<A> {
    pub address: A,
    pub mask: u32,
    pub preferred: Option<u32>,
    pub valid: Option<u32>,
    pub local_address: Option<IpAddr<A>>,
}

#[derive(serde::Deserialize, Debug)]
pub struct IpAddr<A> {
    pub address: A,
    pub mask: u32,
}

impl<A: std::str::FromStr> IpAddr<A> {
    pub fn deserialize_source_ip<'de, D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Self, D::Error> {
        let str: &str = serde::Deserialize::deserialize(deserializer)?;

        let Some(pos) = str.chars().position(|ch| ch == '/') else {
            return Err(serde::de::Error::missing_field("mask"));
        };
        let (ip, mask) = (&str[..pos], &str[pos + 1..]);

        let ip = A::from_str(ip).map_err(|_| serde::de::Error::missing_field(""))?;
        let mask =
            u32::from_str_radix(mask, 10).map_err(|_| serde::de::Error::missing_field(""))?;

        Ok(IpAddr { address: ip, mask })
    }
}

#[derive(serde::Deserialize, Debug)]
pub struct Route<A> {
    pub target: A,
    pub mask: u32,
    pub next_hop: net::IpAddr,
    pub r#type: Option<u32>,
    pub proto: Option<u32>,
    pub mtu: Option<u32>,
    pub metric: Option<u32>,
    pub table: Option<u32>,
    pub valid: Option<u32>,
    #[serde(deserialize_with = "IpAddr::<std::net::IpAddr>::deserialize_source_ip")]
    pub source: IpAddr<net::IpAddr>,
}

#[derive(serde::Deserialize, Debug)]
pub struct UpInfo {
    pub uptime: u32,
    pub l3_device: Option<String>,
    pub updated: Option<Vec<Update>>,
    pub ip4table: Option<u32>,
    pub ip6table: Option<u32>,
    pub metric: u32,
    pub dns_metric: u32,
    pub delegation: bool,
    pub ip6weight: Option<u32>,
    pub ipv4_address: Vec<Addr<net::Ipv4Addr>>,
    pub ipv6_address: Vec<Addr<net::Ipv6Addr>>,
    pub ipv6_prefix: Vec<IpPrefix<net::Ipv6Addr>>,
    pub ipv6_prefix_assignment: Vec<PrefixAssignment<net::Ipv6Addr>>,
    pub route: Vec<Route<net::IpAddr>>,
    pub dns_server: Vec<net::IpAddr>,
    pub dns_search: Vec<String>,
    pub neighbors: Vec<Neighbor<net::IpAddr>>,
    pub inactive: Inactive,
}

#[derive(serde::Deserialize, Debug)]
pub struct Error {
    pub subsystem: String,
    pub code: String,
    pub data: Option<Vec<String>>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Data {
    pub zone: Option<String>,
    #[serde(flatten)]
    pub other: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Neighbor<A> {
    pub mac: Option<String>,
    pub address: A,
    pub proxy: Option<u32>,
    pub router: Option<u32>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Inactive {
    #[serde(rename = "ipv4-address")]
    pub ipv4_address: Vec<net::Ipv4Addr>,
    #[serde(rename = "ipv6-address")]
    pub ipv6_address: Vec<net::Ipv6Addr>,
    pub route: Vec<Route<net::IpAddr>>,
    #[serde(rename = "dns-server")]
    pub dns_server: Vec<net::IpAddr>,
    #[serde(rename = "dns-search")]
    pub dns_search: Vec<String>,
    pub neighbors: Vec<Neighbor<net::IpAddr>>,
}

request::request!(
    NetworkDump {},
    Request::CALL,
    SUBSYSTEM_INTERFACE,
    "dump",
    NetworkInfos
);

// all network interfaces, eg. `network.interface.*`  have functions that can be called
// (though they all share the same functions & return types)
#[derive(Debug)]
struct NetworkInterface<'a, I> {
    itf: &'a str,
    request: Request<'a, I>,
}

macro_rules! network_interface_cmd {
    ($name:ident { $($field:ident: $field_ty:ty),* }, $method:expr, $fn_name:expr) => {
        paste::paste! {
            #[serde_with::skip_serializing_none]
            #[derive(serde::Serialize, Debug)]
            struct [<$name Inner>] <'a> {
                $(
                    $field: $field_ty,
                 )*
                #[serde(skip)]
                _pd: core::marker::PhantomData<&'a ()>,
            }

            #[derive(Debug)]
            pub struct $name <'a, I> {
                request: NetworkInterface<'a, I>,
                inner: [<$name Inner>]<'a>,
            }

            impl <'a, I> Request<'a, I> {
                pub fn [<into_ $name:snake>](self, network_itf: &'a str, $($field: $field_ty,)*) -> $name<'a, I> {
                    $name {
                        request: NetworkInterface {
                            request: self,
                            itf: network_itf,
                        },
                        inner: [<$name Inner>] {
                            $(
                                $field,
                             )*
                            _pd: core::marker::PhantomData,
                        }
                    }
                }
            }

            impl <'a, I: serde::Serialize> super::Requested for $name<'a, I> {
                fn prepare(self) -> serde_json::Value {
                    let Self {
                        request: NetworkInterface {
                            itf,
                            request,
                        },
                        inner,
                    } = self;

                    let arguments = serde_json::to_value(&inner).unwrap();

                    serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": request.id,
                        "method": $method,
                        "params": [
                            request.session,
                            itf,
                            $fn_name,
                            arguments,
                        ]
                    })

                }
            }
        }
    };

    ($name:ident { $($field:ident: $field_ty:ty),* }, $method:expr, $fn_name:expr, $ret:ty) => {
        network_interface_cmd!($name { $($field : $field_ty),* }, $method, $fn_name);

        impl <'a, 'de, I: serde::Serialize + serde::de::DeserializeOwned> crate::response::Responded<'de, I> for $name<'a, I> {
            type Response = $ret;

            async fn request(self, mut writer: &mut [u8], stream: &mut async_std::net::TcpStream) -> Result<crate::response::Response<Result<<Self::Response as crate::response::Responsive<'de, I>>::Output, crate::response::ResponseError>, I>, Box<dyn std::error::Error>> {
                use async_std::io::{ReadExt, WriteExt};

                let req_bytes = crate::RequestWriter::new(self).write(&mut writer);

                let _ = stream.write(req_bytes).await?;

                let mut json = Vec::new();
                loop {
                    let len = stream.peek(writer).await?;

                    if len == 0 || matches!(&writer[..len], crate::Response::EMPTY_RESPONSE) {
                        let _ = stream.read(writer).await?;
                        continue;
                    }
                    let mut response = async_h1::client::decode(stream.clone()).await?;
                    response.take_body().read_to_end(&mut json).await?;
                    break;
                }

                let mut deserializer = serde_json::Deserializer::from_slice(&json);
                Ok(<Self::Response as crate::response::Responsive<'_, I>>::deserialize_into(&mut deserializer)?)
            }
       }
    }
}

network_interface_cmd!(NetworkInterfaceUp {}, Request::CALL, "up");
network_interface_cmd!(NetworkInterfaceDown {}, Request::CALL, "down");
network_interface_cmd!(NetworkInterfaceRenew {}, Request::CALL, "renew");
network_interface_cmd!(
    NetworkInterfaceStatus {},
    Request::CALL,
    "status",
    serde_json::Value
);
network_interface_cmd!(NetworkInterfacePrepare {}, Request::CALL, "prepare");
network_interface_cmd!(
    NetworkInterfaceDump {},
    Request::CALL,
    "dump",
    serde_json::Value
);
network_interface_cmd!(NetworkInterfaceAddDevice{name: &'a str, link_ext: bool}, Request::CALL, "add_device");
network_interface_cmd!(NetworkInterfaceRemoveDevice{name: &'a str, link_ext: bool}, Request::CALL, "remove_device");
network_interface_cmd!(
    NetworkInterfaceNotifyProto {},
    Request::CALL,
    "notify_proto"
);
network_interface_cmd!(NetworkInterfaceRemove {}, Request::CALL, "remove");
network_interface_cmd!(NetworkInterfaceSetData {}, Request::CALL, "set_data");
