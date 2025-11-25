pub mod dhcp;
pub mod file;
pub mod hostapd;
pub mod iwinfo;
pub mod log;
pub mod luci;
pub mod luci_rpc;
pub mod network;
pub mod session;
pub mod system;
pub mod uci;

#[derive(Debug, Clone)]
pub struct Request<'a, I = u16> {
    pub(crate) session: &'a str,
    pub(crate) id: I,
}

impl<'a, I> Request<'a, I> {
    pub fn new(session: &'a str, id: I) -> Self {
        Self { session, id }
    }
}

impl Request<'_, ()> {
    pub(crate) const CALL: &'static str = "call";
}

pub trait Requested: Sized {
    fn prepare(self) -> serde_json::Value;
}

mod req {
    macro_rules! request {
        ($name:ident { $($field:ident: $field_ty:ty),* }, $method:expr, $subsystem:expr, $fn_name:expr) => {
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
                    request: Request<'a, I>,
                    inner: [<$name Inner>]<'a>,
                }

                impl <'a, I> Request<'a, I> {
                    pub fn [<into_ $name:snake>](self, $($field: $field_ty,)*) -> $name<'a, I> {
                        $name {
                            request: self,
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
                            request,
                            inner,
                        } = self;

                        let arguments = serde_json::to_value(&inner).unwrap();

                        serde_json::json!({
                            "jsonrpc": "2.0",
                            "id": request.id,
                            "method": $method,
                            "params": [
                                request.session,
                                $subsystem,
                                $fn_name,
                                arguments,
                            ]
                        })
                    }
                }
            }
        };

        ($name:ident { $($field:ident: $field_ty:ty),* }, $method:expr, $subsystem:expr, $fn_name:expr, $ret:ty) => {
            request::request!($name { $($field : $field_ty),* }, $method, $subsystem, $fn_name);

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
    pub(crate) use request;
}

pub(crate) use req::request;

#[test]
fn request() {
    request!(Test { test_field: String }, "test", "::test", "test_fn");

    let req = Request::new("a", 0);
    let test = req.into_test(String::from("test_value"));
    assert_eq!(
        test.prepare(),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 0,
            "method": "test",
            "params": [
                "a",
                "::test",
                "test_fn",
                {
                    "test_field": "test_value"
                },
            ]
        })
    )
}

#[test]
fn optional_request() {
    request!(Test2 {test_field: Option<String>, test_field2: u32 }, "test", "::test", "test_fn");

    let req = Request::new("a", 0);
    let test = req.into_test2(None, 1);
    assert_eq!(
        test.prepare(),
        serde_json::json!({
            "jsonrpc": "2.0",
            "id": 0,
            "method": "test",
            "params": [
                "a",
                "::test",
                "test_fn",
                {
                    "test_field2": 1,
                },
            ]
        })
    )
}
