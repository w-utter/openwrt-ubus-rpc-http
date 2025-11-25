use crate::request::{self, Request};
const SUBSYSTEM: &'static str = "luci";
use crate::response::{self, ListResult, NamedObject, NamedObjects, Response, ResponseError};

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum InitAction {
    Enable,
    Disable,
    Start,
    Stop,
    Restart,
    Reload,
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum StatMode {
    Interface,
    Wireless,
    Conntrack,
    Load,
}

// https://github.com/openwrt/luci/blob/master/modules/luci-base/root/usr/share/rpcd/ucode/luci

request::request!(
    LuciVersion {},
    Request::CALL,
    SUBSYSTEM,
    "getVersion",
    serde_json::Value
);

#[derive(serde::Deserialize, Debug)]
struct UnnamedStartupScript {
    #[serde(rename = "index")]
    priority: u32,
    enabled: bool,
}

#[derive(Debug)]
pub struct StartupScript {
    pub name: String,
    pub priority: u32,
    pub enabled: bool,
}

pub struct IL;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for IL {
    type Output = Vec<StartupScript>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(Response::<Result::<(u16, NamedObjects<UnnamedStartupScript>), ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1.inner.into_iter().map(|NamedObject {
                    name,
                    inner: UnnamedStartupScript {
                    priority,
                    enabled
                }}| StartupScript {
                    name,
                    priority,
                    enabled
                }).collect()
            }))
    }
}

request::request!(LuciInitList{name: Option<&'a str>}, Request::CALL, SUBSYSTEM, "getInitList", IL);
request::request!(LuciInitAction{name: Option<&'a str>, action: InitAction}, Request::CALL, SUBSYSTEM, "setInitAction");
request::request!(
    LuciUnixTime {},
    Request::CALL,
    SUBSYSTEM,
    "getUnixtime",
    serde_json::Value
);
request::request!(
    LuciLocalTime {},
    Request::CALL,
    SUBSYSTEM,
    "getLocaltime",
    serde_json::Value
);
request::request!(
    LuciSetLocalTime { time: u64 },
    Request::CALL,
    SUBSYSTEM,
    "setLocaltime"
);

#[derive(serde::Deserialize)]
struct UnnamedTimezone {
    tzstring: String,
}

#[derive(Debug)]
pub struct Timezone {
    pub timezone: String,
    pub tz: String,
}

pub struct TZ;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for TZ {
    type Output = Vec<Timezone>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(Response::<Result::<(u16, NamedObjects<UnnamedTimezone>), ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1.inner.into_iter().map(|NamedObject {
                    name: timezone,
                    inner: UnnamedTimezone {
                        tzstring: tz,
                    }
                }| Timezone {
                    timezone,
                    tz,
                }).collect()
            }))
    }
}

request::request!(
    LuciTimezones {},
    Request::CALL,
    SUBSYSTEM,
    "getTimezones",
    TZ
);

#[derive(serde::Deserialize)]
struct UnnamedLED {
    #[serde(deserialize_with = "optional_string")]
    active_trigger: Option<String>,
    brightness: u32,
    max_brightness: u32,
    triggers: Vec<String>,
}

pub fn optional_string<'de, D: serde::de::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    let str: &str = serde::Deserialize::deserialize(deserializer)?;
    Ok(if str == "none" {
        None
    } else {
        Some(str.to_owned())
    })
}

#[derive(Debug)]
pub struct LED {
    pub name: String,
    pub active_trigger: Option<String>,
    pub brightness: u32,
    pub max_brightness: u32,
    pub triggers: Vec<String>,
}

pub struct Leds;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for Leds {
    type Output = Vec<LED>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, NamedObjects<UnnamedLED>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| {
                objs.1
                    .inner
                    .into_iter()
                    .map(
                        |NamedObject {
                             name,
                             inner:
                                 UnnamedLED {
                                     active_trigger,
                                     brightness,
                                     max_brightness,
                                     triggers,
                                 },
                         }| LED {
                            name,
                            active_trigger,
                            brightness,
                            max_brightness,
                            triggers,
                        },
                    )
                    .collect()
            }),
        )
    }
}

request::request!(LuciLeds {}, Request::CALL, SUBSYSTEM, "getLEDs", Leds);

#[derive(Debug, serde::Deserialize)]
pub struct UsbDevices {
    pub devices: Vec<UsbDevice>,
    pub ports: Vec<Port>,
}

#[derive(Debug, serde::Deserialize)]
pub struct UsbDevice {
    pub id: String,
    pub vid: u32,
    pub pid: u32,
    pub vendor: String,
    pub product: String,
    pub speed: i32,
}

#[derive(Debug, serde::Deserialize)]
pub struct Port {
    pub port: String,
    pub device: String,
}

pub struct UD;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for UD {
    type Output = UsbDevices;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, UsbDevices), ResponseError>, I>::deserialize(deserializer)?
                .map(|objs| objs.1),
        )
    }
}

request::request!(
    LuciUsbDevices {},
    Request::CALL,
    SUBSYSTEM,
    "getUSBDevices",
    UD
);

#[derive(serde::Deserialize, Debug)]
pub struct ConntrackHelper {
    pub description: String,
    pub family: String,
    pub module: String,
    pub name: String,
    pub port: String,
    pub proto: String,
}

pub struct H;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for H {
    type Output = Vec<ConntrackHelper>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(Response::<Result::<(u16, ListResult<Vec<ConntrackHelper>>), ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1.result
            }))
    }
}

request::request!(
    LuciConntrackHelpers {},
    Request::CALL,
    SUBSYSTEM,
    "getConntrackHelpers",
    H
);

#[derive(Debug, serde::Deserialize)]
pub struct Features {
    #[serde(default)]
    pub firewall: bool,
    #[serde(default)]
    pub firewall4: bool,
    #[serde(default)]
    pub opkg: bool,
    #[serde(default)]
    pub bonding: bool,
    #[serde(default)]
    pub mii_tool: bool,
    #[serde(default)]
    pub offloading: bool,
    #[serde(default)]
    pub br2684ctl: bool,
    #[serde(default)]
    pub swconfig: bool,
    #[serde(default)]
    pub zram: bool,
    #[serde(default)]
    pub sysntpd: bool,
    #[serde(default)]
    pub ipv6: bool,
    #[serde(default)]
    pub dropbear: bool,
    #[serde(default)]
    pub cabundle: bool,
    #[serde(default)]
    pub relayd: bool,
    #[serde(default)]
    pub apk: bool,
    #[serde(default)]
    pub wifi: bool,
    #[serde(default)]
    pub ufpd: bool,
    #[serde(default)]
    pub vrf: bool,
    #[serde(default)]
    pub netifd_vrf: bool,
    #[serde(default)]
    pub hostapd: Option<WifiFeatures>,
    #[serde(default)]
    pub wpasupplicant: Option<WifiFeatures>,
    #[serde(flatten)]
    pub dnsmasq: Option<std::collections::HashMap<String, bool>>,
    #[serde(flatten)]
    pub odhcpd: Option<std::collections::HashMap<String, bool>>,
    #[serde(default)]
    pub ipset: Vec<String>,
}

#[derive(serde::Deserialize, Debug)]
pub struct WifiFeatures {
    #[serde(rename = "11ac", default)]
    pub _11ac: bool,
    #[serde(rename = "11ax", default)]
    pub _11ax: bool,
    #[serde(rename = "11be", default)]
    pub _11be: bool,
    #[serde(rename = "11r", default)]
    pub _11r: bool,
    #[serde(default)]
    pub acs: bool,
    #[serde(default)]
    pub eap: bool,
    #[serde(default)]
    pub mesh: bool,
    #[serde(default)]
    pub ocv: bool,
    #[serde(default)]
    pub owe: bool,
    #[serde(default)]
    pub sae: bool,
    #[serde(default)]
    pub suiteb192: bool,
    #[serde(default)]
    pub wep: bool,
    #[serde(default)]
    pub wps: bool,
}

pub struct F;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for F {
    type Output = Features;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, Features), ResponseError>, I>::deserialize(deserializer)
                .unwrap()
                .map(|objs| objs.1),
        )
    }
}

request::request!(LuciFeatures {}, Request::CALL, SUBSYSTEM, "getFeatures", F);

#[derive(Debug, serde::Deserialize)]
pub struct SwConfigFeatures {
    pub switch_title: Option<String>,
    pub num_vlans: Option<u32>,
    pub min_vid: Option<u32>,
    pub vid_option: Option<String>,
    pub vlan4k_option: Option<String>,
    pub learning_option: Option<String>,
    pub mirror_option: Option<String>,
    pub jumbo_option: Option<String>,
}

pub struct SCF;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for SCF {
    type Output = SwConfigFeatures;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, SwConfigFeatures), ResponseError>, I>::deserialize(
                deserializer,
            )
            .unwrap()
            .map(|objs| objs.1),
        )
    }
}

request::request!(LuciSwConfigFeatures{switch: &'a str}, Request::CALL, SUBSYSTEM, "getSwconfigFeatures", SCF);

#[derive(serde::Deserialize, Debug)]
pub struct SwitchPort {
    pub port: u32,
    pub duplex: bool,
    pub speed: i32,
    pub link: bool,
    pub auto: bool,
    pub rxflow: bool,
    pub txflow: bool,
}

pub struct Ps;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for Ps {
    type Output = Vec<SwitchPort>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, ListResult<Vec<SwitchPort>>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.result),
        )
    }
}

//FIXME: a lot of these rpc's can (fail/return nothing) by giving only a 'error' field which needs to be handled
request::request!(LuciSwConfigPortState{switch: &'a str}, Request::CALL, SUBSYSTEM, "getSwconfigPortState", Ps);
request::request!(LuciSetPassword{username: &'a str, password: &'a str}, Request::CALL, SUBSYSTEM, "setPassword");

#[derive(serde::Deserialize)]
struct UnnamedBlockDevice {
    #[serde(rename = "dev")]
    dev_path: String,
    size: u32,
    r#type: Option<String>,
}

#[derive(Debug)]
pub struct BlockDevice {
    pub dev: String,
    pub dev_path: String,
    pub size: u32,
    pub r#type: Option<String>,
}

pub struct BlockDevices;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for BlockDevices {
    type Output = Vec<BlockDevice>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(Response::<Result::<(u16, NamedObjects<UnnamedBlockDevice>), ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1.inner.into_iter().map(|NamedObject {
                    name: dev,
                    inner: UnnamedBlockDevice {
                        dev_path,
                        r#type,
                        size,
                    }
                }| BlockDevice {
                    dev,
                    dev_path,
                    r#type,
                    size,
                }).collect()
            }))
    }
}

request::request!(
    LuciBlockDevices {},
    Request::CALL,
    SUBSYSTEM,
    "getBlockDevices",
    BlockDevices
);
request::request!(
    LuciSetBlockDetect {},
    Request::CALL,
    SUBSYSTEM,
    "setBlockDetect"
);

#[derive(serde::Deserialize, Debug)]
pub struct MountPoint {
    pub device: String,
    pub mount: String,
    pub size: u32,
    pub avail: u32,
    pub free: u32,
}

pub struct MP;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for MP {
    type Output = Vec<MountPoint>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, ListResult<Vec<MountPoint>>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.result),
        )
    }
}

request::request!(
    LuciMountPoints {},
    Request::CALL,
    SUBSYSTEM,
    "getMountPoints",
    MP
);

//https://github.com/openwrt/luci/blob/6cb0bebf5f9a07fce7e9c817550050f5ce135500/modules/luci-mod-status/src/luci-bwc.c#L2
response::response!(Connections {
    time: u32,
    udp: u32,
    tcp: u32,
    other: u32
});
// loads after 1min, 5min, & 15min
response::response!(Loads {
    time: u32,
    minute: u16,
    minute5: u16,
    minute16: u16
});
response::response!(Traffics {
    time: u32,
    rx_bytes: u64,
    rx_packets: u64,
    tx_bytes: u64,
    tx_packets: u64
});
response::response!(Radios {
    time: u32,
    rate: u16,
    rssi: u8,
    noise: u8
});

impl From<Vec<Connections>> for Stats {
    fn from(f: Vec<Connections>) -> Stats {
        Stats::Connections(f)
    }
}

impl From<Vec<Loads>> for Stats {
    fn from(f: Vec<Loads>) -> Stats {
        Stats::Loads(f)
    }
}

impl From<Vec<Traffics>> for Stats {
    fn from(f: Vec<Traffics>) -> Stats {
        Stats::Traffics(f)
    }
}

impl From<Vec<Radios>> for Stats {
    fn from(f: Vec<Radios>) -> Stats {
        Stats::Radios(f)
    }
}

#[derive(Debug)]
pub enum Stats {
    Connections(Vec<Connections>),
    Loads(Vec<Loads>),
    Traffics(Vec<Traffics>),
    Radios(Vec<Radios>),
}

pub struct LuciRealtimeStats<'a, I> {
    inner: LuciRealtimeStatsInner<'a>,
    request: Request<'a, I>,
}

impl<'a, I> Request<'a, I> {
    pub fn into_luci_realtime_stats(
        self,
        mode: StatMode,
        device: Option<&'a str>,
    ) -> LuciRealtimeStats<'a, I> {
        LuciRealtimeStats {
            request: self,
            inner: LuciRealtimeStatsInner { mode, device },
        }
    }
}

#[serde_with::skip_serializing_none]
#[derive(serde::Serialize, Debug)]
struct LuciRealtimeStatsInner<'a> {
    mode: StatMode,
    device: Option<&'a str>,
}

impl<'a, I: serde::Serialize> super::Requested for LuciRealtimeStats<'a, I> {
    fn prepare(self) -> serde_json::Value {
        let Self { request, inner } = self;

        let arguments = serde_json::to_value(&inner).unwrap();

        serde_json::json!({
            "jsonrpc": "2.0",
            "id": request.id,
            "method": Request::CALL,
            "params": [
                request.session,
                SUBSYSTEM,
                "getRealtimeStats",
                arguments,
            ]
        })
    }
}

pub struct S<O>(core::marker::PhantomData<O>);

impl<'de, I: serde::Deserialize<'de>, O: serde::Deserialize<'de> + Into<Stats>>
    crate::response::Responsive<'de, I> for S<O>
{
    type Output = Stats;
    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;

        Ok(response::Response::<Result::<(u16, ListResult<O>), response::ResponseError>, I>::deserialize(deserializer)?
        .map(|objs| {
            objs.1.result.into()
        }))
    }
}

impl<'a, 'de, I: serde::Serialize + serde::de::DeserializeOwned> crate::response::Responded<'de, I>
    for LuciRealtimeStats<'a, I>
{
    type Response = S<Vec<Connections>>;

    async fn request(
        self,
        mut writer: &mut [u8],
        stream: &mut async_std::net::TcpStream,
    ) -> Result<
        crate::response::Response<
            Result<
                <Self::Response as crate::response::Responsive<'de, I>>::Output,
                crate::response::ResponseError,
            >,
            I,
        >,
        Box<dyn std::error::Error>,
    > {
        let kind = self.inner.mode;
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

        Ok(match kind {
            StatMode::Interface => {
                <S<Vec<Traffics>> as crate::response::Responsive<'_, I>>::deserialize_into(
                    &mut deserializer,
                )?
            }
            StatMode::Wireless => {
                <S<Vec<Radios>> as crate::response::Responsive<'_, I>>::deserialize_into(
                    &mut deserializer,
                )?
            }
            StatMode::Conntrack => {
                <S<Vec<Connections>> as crate::response::Responsive<'_, I>>::deserialize_into(
                    &mut deserializer,
                )?
            }
            StatMode::Load => {
                <S<Vec<Loads>> as crate::response::Responsive<'_, I>>::deserialize_into(
                    &mut deserializer,
                )?
            }
        })
    }
}

// https://github.com/openwrt/luci/blob/2eac826ea01b7b48dcdd983b1f5ceb9cc77b8f7b/modules/luci-base/ucode/sys.uc#L31
#[derive(serde::Deserialize, Debug)]
pub struct Conntrack {
    pub bytes: u32,
    pub packets: u32,
    pub src: std::net::IpAddr,
    pub dst: std::net::IpAddr,
    pub sport: String,
    pub dport: String,
    pub layer3: String,
    pub layer4: String,
    pub timeout: u32,
    pub zone: Option<String>,
    pub r#use: Option<String>,
    pub mark: Option<String>,
    #[serde(flatten)]
    pub other: std::collections::HashMap<String, serde_json::Value>,
}

pub struct CTL;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for CTL {
    type Output = Vec<Conntrack>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, ListResult<Vec<Conntrack>>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.result),
        )
    }
}

request::request!(
    LuciConntrackList {},
    Request::CALL,
    SUBSYSTEM,
    "getConntrackList",
    CTL
);

#[derive(Debug, serde::Deserialize)]
pub struct Process {
    #[serde(rename = "PID")]
    pub pid: String,
    #[serde(rename = "PPID")]
    pub ppid: String,
    #[serde(rename = "STAT")]
    pub stat: String,
    #[serde(rename = "USER")]
    pub user: String,
    #[serde(rename = "VSZ")]
    pub vsz: String,
    #[serde(rename = "%CPU")]
    pub cpu: String,
    #[serde(rename = "%MEM")]
    pub mem: String,
    #[serde(rename = "COMMAND")]
    pub command: String,
}

pub struct P;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for P {
    type Output = Vec<Process>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, ListResult<Vec<Process>>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.result),
        )
    }
}

request::request!(
    LuciProcessList {},
    Request::CALL,
    SUBSYSTEM,
    "getProcessList",
    P
);
request::request!(
    LuciBuiltinEthernetPorts {},
    Request::CALL,
    SUBSYSTEM,
    "getBuiltinEthernetPorts",
    serde_json::Value
);
