use crate::request::{self, Request};
use crate::response::{ListResults, Response, ResponseError, Responsive};
const SUBSYSTEM: &'static str = "iwinfo";

// https://openwrt.org/docs/guide-developer/ubus/iwinfo
// https://github.com/openwrt/rpcd/blob/483263c7b0cd3922b93be2cf9dad5eeccbb9fedb/iwinfo.c#L23

request::request!(
    IwInfoDevices {},
    Request::CALL,
    SUBSYSTEM,
    "devices",
    serde_json::Value
);

use crate::luci_rpc::UnnamedIwInfo;
pub struct Info;

impl<'de, I: serde::Deserialize<'de>> Responsive<'de, I> for Info {
    type Output = UnnamedIwInfo;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, UnnamedIwInfo), ResponseError>, I>::deserialize(deserializer)?
                .map(|objs| objs.1),
        )
    }
}

request::request!(IwInfoInfo{ device: &'a str }, Request::CALL, SUBSYSTEM, "info", Info);

#[derive(serde::Deserialize, Debug)]
pub enum Mode {
    Unknown,
    Master,
    #[serde(rename = "Ad-Hoc")]
    AdHoc,
    Client,
    #[serde(rename = "Master (VLAN)")]
    MasterVlan,
    WDS,
    #[serde(rename = "Mesh Point")]
    MeshPoint,
    #[serde(rename = "P2P Client")]
    P2PClient,
    #[serde(rename = "P2P Go")]
    P2PGo,
}

#[derive(serde::Deserialize, Debug)]
pub struct Scan {
    pub ssid: Option<String>,
    pub bssid: String,
    pub mode: Mode,
    pub band: Option<u32>,
    pub channel: u32,
    pub mhz: u32,
    pub signal: u32,
    pub quality: u32,
    pub quality_max: u32,
    pub ht_operation: Option<HtOperation>,
    pub vht_operation: Option<VhtOperation>,
    pub he_operation: Option<HeOperation>,
    pub eht_operation: Option<EhtOperation>,
    pub encryption: crate::luci_rpc::OptionalEncryption,
}

#[derive(serde::Deserialize, Debug)]
pub struct HtOperation {
    pub primary_channel: u32,
    pub secondary_channel_offset: String,
    pub channel_width: u32,
}

#[derive(serde::Deserialize, Debug)]
pub struct VhtOperation {
    pub channel_width: u32,
    pub center_freq_1: u32,
    pub center_freq_2: u32,
}

#[derive(serde::Deserialize, Debug)]
pub struct HeOperation {
    pub channel_width: u32,
    pub center_freq_1: u32,
    pub center_freq_2: u32,
}

#[derive(serde::Deserialize, Debug)]
pub struct EhtOperation {
    pub channel_width: u32,
    pub center_freq_1: u32,
    pub center_freq_2: u32,
}

pub struct SL;

impl<'de, I: serde::Deserialize<'de>> Responsive<'de, I> for SL {
    type Output = Vec<Scan>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, ListResults<Vec<Scan>>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.results),
        )
    }
}

request::request!(IwInfoScan{ device: &'a str }, Request::CALL, SUBSYSTEM, "scan", serde_json::Value);

#[derive(serde::Deserialize, Debug)]
pub struct Assoc {
    pub mac: String,
    pub signal: u32,
    pub signal_avg: u32,
    pub noise: u32,
    pub inactive: u32,
    pub connected_time: u32,
    pub thr: u32,
    pub authorized: bool,
    pub authenticated: bool,
    pub preable: String,
    pub wme: bool,
    pub mfp: bool,
    pub tdls: bool,
    #[serde(rename = "mesh llid")]
    pub mesh_llid: u16,
    #[serde(rename = "mesh plid")]
    pub mesh_plid: u16,
    #[serde(rename = "mesh plink")]
    pub mesh_plink: String,
    #[serde(rename = "mesh local PS")]
    pub mesh_local_ps: String,
    #[serde(rename = "mesh peer PS")]
    pub mesh_peer_ps: String,
    #[serde(rename = "mesh non-peer PS")]
    pub mesh_nonpeer_ps: String,
    pub rx: AssocRx,
    pub tx: AssocTx,
}

#[derive(serde::Deserialize, Debug)]
pub struct AssocRx {
    pub drop_misc: u64,
    pub packets: u32,
    pub bytes: u32,
    #[serde(flatten)]
    pub rate_info: RateInfo,
}

#[derive(serde::Deserialize, Debug)]
pub struct AssocTx {
    pub failed: u32,
    pub retries: u32,
    pub packets: u32,
    pub bytes: u64,
    pub rate_info: RateInfo,
}

#[derive(serde::Deserialize, Debug)]
pub struct RateInfo {
    pub ht: bool,
    pub vht: bool,
    pub he: bool,
    pub eht: bool,
    pub mhz: u32,
    pub rate: u32,
    pub mcs: Option<u32>,
    #[serde(rename = "40mhz")]
    pub _40mhz: Option<bool>,
    pub short_gi: Option<bool>,
    pub nss: Option<u32>,
    pub he_gi: Option<u32>,
    pub he_dcm: Option<u32>,
    pub eht_gi: Option<u32>,
}

pub struct AL;

impl<'de, I: serde::Deserialize<'de>> Responsive<'de, I> for AL {
    type Output = Vec<Assoc>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, ListResults<Vec<Assoc>>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.results),
        )
    }
}

request::request!(IwInfoAssocList{ device: &'a str, mac: Option<&'a str> }, Request::CALL, SUBSYSTEM, "assoclist", AL);

#[derive(serde::Deserialize, Debug)]
pub struct FrequencyInfo {
    pub channel: u32,
    pub mhz: u32,
    pub restricted: bool,
}

pub struct F;

impl<'de, I: serde::Deserialize<'de>> Responsive<'de, I> for F {
    type Output = Vec<FrequencyInfo>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(Response::<Result::<(u16, ListResults<Vec<FrequencyInfo>>), ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1.results
            }))
    }
}

request::request!(IwInfoFreqList{ device: &'a str}, Request::CALL, SUBSYSTEM, "freqlist", F);

#[derive(serde::Deserialize, Debug)]
pub struct TxPower {
    pub dbm: i32,
    pub mw: i32,
    #[serde(default)]
    pub active: bool,
}

pub struct TPL;

impl<'de, I: serde::Deserialize<'de>> Responsive<'de, I> for TPL {
    type Output = Vec<TxPower>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, ListResults<Vec<TxPower>>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.results),
        )
    }
}

request::request!(IwInfoTxPowerList{ device: &'a str}, Request::CALL, SUBSYSTEM, "txpowerlist", TPL);

#[derive(serde::Deserialize, Debug)]
pub struct Country {
    pub code: String,
    pub country: String,
    pub iso3166: String,
    #[serde(default)]
    pub active: bool,
}

pub struct CL;

impl<'de, I: serde::Deserialize<'de>> Responsive<'de, I> for CL {
    type Output = Vec<Country>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(
            Response::<Result<(u16, ListResults<Vec<Country>>), ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.results),
        )
    }
}

request::request!(IwInfoCountryList{ device: &'a str}, Request::CALL, SUBSYSTEM, "countrylist", CL);

request::request!(IwInfoPhyName{ device: &'a str}, Request::CALL, SUBSYSTEM, "phyname", serde_json::Value);
request::request!(IwInfoSurvey{ device: &'a str}, Request::CALL, SUBSYSTEM, "survey", serde_json::Value);
