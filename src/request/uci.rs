use crate::request::{self, Request};
use crate::response;
const SUBSYSTEM: &'static str = "uci";

// https://openwrt.org/docs/guide-developer/ubus/uci

request::request!(UciConfigs {}, Request::CALL, SUBSYSTEM, "configs");

#[derive(serde::Deserialize)]
struct UnnamedGet {
    #[serde(rename = ".anonymous")]
    anonymous: bool,
    #[serde(rename = ".type")]
    r#type: String,
    #[serde(rename = ".name")]
    name: String,
    #[serde(rename = ".index")]
    _index: u32,
    #[serde(flatten)]
    additional_fields: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug)]
pub struct Get {
    pub value: String,
    pub anonymous: bool,
    pub r#type: String,
    pub name: String,
    pub additional_fields: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize)]
struct GetValues<I> {
    values: I,
}

pub struct Getter;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for Getter {
    type Output = Vec<Get>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<response::Response<Result<Self::Output, response::ResponseError>, I>, D::Error>
    {
        use serde::de::Deserialize;
        Ok(response::Response::<
            Result<(u16, GetValues<response::NamedObjects<UnnamedGet>>), response::ResponseError>,
            I,
        >::deserialize(deserializer)?
        .map(|objs| {
            objs.1
                .values
                .inner
                .into_iter()
                .map(
                    |response::NamedObject {
                         name: value,
                         inner:
                             UnnamedGet {
                                 anonymous,
                                 r#type,
                                 name,
                                 _index: _,
                                 additional_fields,
                             },
                     }| Get {
                        value,
                        anonymous,
                        r#type,
                        name,
                        additional_fields,
                    },
                )
                .collect()
        }))
    }
}

request::request!(UciGet{config: &'a str, section: Option<&'a str>, option: Option<&'a str>, r#type: Option<&'a str>, ubus_rpc_session: Option<&'a str>}, Request::CALL, SUBSYSTEM, "get", Getter);
request::request!(UciState{config: &'a str, section: Option<&'a str>, option: Option<&'a str>, r#type: Option<&'a str>, ubus_rpc_session: Option<&'a str>}, Request::CALL, SUBSYSTEM, "state", serde_json::Value);
request::request!(UciDelete{config: &'a str, section: Option<&'a str>, option: Option<&'a str>, r#type: Option<&'a str>, ubus_rpc_session: Option<&'a str>}, Request::CALL, SUBSYSTEM, "delete");

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ChangeOp {
    Add,
    Set,
    Remove,
    Order,
    #[serde(rename = "list-add")]
    ListAdd,
    #[serde(rename = "list-del")]
    ListDelete,
    Rename,
}

response!(Change { operation: ChangeOp, id: String, name: Option<String>, value: Option<String> });

#[derive(serde::Deserialize)]
pub struct Changes {
    changes: Vec<Change>,
}

pub struct C;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for C {
    type Output = Vec<Change>;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<response::Response<Result<Self::Output, response::ResponseError>, I>, D::Error>
    {
        use serde::de::Deserialize;
        Ok(
            response::Response::<Result<(u16, Changes), response::ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.changes),
        )
    }
}

request::request!(UciChanges{config: &'a str, ubus_rpc_session: Option<&'a str>}, Request::CALL, SUBSYSTEM, "changes", C);
request::request!(
    UciReloadConfig {},
    Request::CALL,
    SUBSYSTEM,
    "reload_config"
);
