use crate::response::{self, NamedObject, NamedObjects, Response, ResponseError};

pub struct UserLogin<'a, I> {
    id: I,
    username: &'a str,
    password: &'a str,
}

// https://github.com/openwrt/rpcd/blob/483263c7b0cd3922b93be2cf9dad5eeccbb9fedb/session.c#L221C1-L221C20
// TODO: this should be moved to its own thing.
#[derive(serde::Deserialize, Debug)]
struct UnnamedLogin {
    acls: Option<NamedObjects<NamedObjects<Vec<String>>>>,
    ubus_rpc_session: String,
    timeout: u32,
    expires: u32,
    data: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug)]
pub struct Acls {
    pub systems: Vec<AclsSystem>,
}

#[derive(Debug)]
pub struct AclsSystem {
    pub name: String,
    pub subsystems: Vec<AclsSubsystem>,
}

#[derive(Debug)]
pub struct AclsSubsystem {
    pub name: String,
    pub functions: Vec<String>,
}

#[derive(Debug)]
pub struct LoginData {
    pub fields: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(Debug)]
pub struct Login {
    pub acls: Option<Acls>,
    pub ubus_rpc_session: String,
    pub timeout: u32,
    pub expires: u32,
    pub data: LoginData,
}

impl From<UnnamedLogin> for Login {
    fn from(f: UnnamedLogin) -> Login {
        let UnnamedLogin {
            acls,
            ubus_rpc_session,
            timeout,
            expires,
            data,
        } = f;

        let acls = acls.map(|systems| {
            let systems = systems
                .inner
                .into_iter()
                .map(
                    |NamedObject {
                         name,
                         inner: system,
                     }| {
                        let subsystems = system
                            .inner
                            .into_iter()
                            .map(
                                |NamedObject {
                                     name,
                                     inner: functions,
                                 }| {
                                    AclsSubsystem { name, functions }
                                },
                            )
                            .collect();

                        AclsSystem { name, subsystems }
                    },
                )
                .collect();

            Acls { systems }
        });

        let data = LoginData { fields: data };

        Login {
            acls,
            ubus_rpc_session,
            timeout,
            expires,
            data,
        }
    }
}

impl<'a, I: serde::Serialize> super::Requested for UserLogin<'a, I> {
    fn prepare(self) -> serde_json::Value {
        let Self {
            username,
            password,
            id,
        } = self;

        serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "call",
            "params": ["00000000000000000000000000000000", "session", "login", { "username": username, "password": password }]
        })
    }
}

pub struct L;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for L {
    type Output = Login;
    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::de::Deserialize;
        Ok(response::Response::<Result::<(u16, UnnamedLogin), response::ResponseError>, I>::deserialize(deserializer)?
        .map(|objs| {
            objs.1.into()
        }))
    }
}

impl<'a, 'de, I: serde::Serialize + serde::de::DeserializeOwned> crate::response::Responded<'de, I>
    for UserLogin<'a, I>
{
    type Response = L;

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
        Ok(
            <Self::Response as crate::response::Responsive<'_, I>>::deserialize_into(
                &mut deserializer,
            )?,
        )
    }
}

pub fn login<'a, I>(username: &'a str, password: &'a str, id: I) -> UserLogin<'a, I> {
    UserLogin {
        username,
        password,
        id,
    }
}

pub struct ListSession<I>(I);

impl<'a, I: serde::Serialize> super::Requested for ListSession<I> {
    fn prepare(self) -> serde_json::Value {
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": self.0,
            "method": "list",
        })
    }
}

impl<'de, I: serde::Serialize + serde::de::DeserializeOwned> crate::response::Responded<'de, I>
    for ListSession<I>
{
    type Response = Vec<String>;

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
        Ok(
            <Self::Response as crate::response::Responsive<'_, I>>::deserialize_into(
                &mut deserializer,
            )?,
        )
    }
}

pub fn list<I>(id: I) -> ListSession<I> {
    ListSession(id)
}
