#[derive(Debug)]
pub struct Response<R, I> {
    pub id: I,
    pub result: R,
}

impl<R, I> Response<Result<R, ResponseError>, I> {
    pub(crate) fn map<U>(self, f: impl FnOnce(R) -> U) -> Response<Result<U, ResponseError>, I> {
        let Response { id, result } = self;

        match result {
            Ok(r) => Response {
                id,
                result: Ok(f(r)),
            },
            Err(e) => Response { id, result: Err(e) },
        }
    }
}

impl Response<(), ()> {
    pub const EMPTY_RESPONSE: &[u8] = b"0\r\n\r\n";
}

#[derive(serde::Deserialize, Debug)]
pub struct ResponseError {
    pub code: i32,
    pub message: String,
}

impl<'de, R: serde::de::Deserialize<'de>, I: serde::de::Deserialize<'de>>
    serde::de::Deserialize<'de> for Response<Result<R, ResponseError>, I>
{
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor<U, T>(core::marker::PhantomData<(U, T)>);

        impl<'de, U: serde::de::Deserialize<'de>, T: serde::de::Deserialize<'de>>
            serde::de::Visitor<'de> for Visitor<U, T>
        {
            type Value = Response<Result<U, ResponseError>, T>;
            fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                formatter.write_str("Response")
            }

            fn visit_map<V: serde::de::MapAccess<'de>>(
                self,
                mut map: V,
            ) -> Result<Self::Value, V::Error> {
                let mut jsonrpc = None;
                let mut id = None;
                let mut result = None;

                while let Some(key) = map.next_key()? {
                    match key {
                        "jsonrpc" => jsonrpc = Some(map.next_value::<&str>()?),
                        "id" => id = Some(map.next_value()?),
                        "error" => result = Some(Err(map.next_value()?)),
                        "result" => {
                            #[derive(serde::Deserialize)]
                            #[serde(untagged)]
                            enum ResultRes<U> {
                                Actual(U),
                                // some older modules sneak this in
                                Num([i32; 1]),
                            }

                            match map.next_value::<ResultRes<U>>()? {
                                ResultRes::Actual(v) => result = Some(Ok(v)),
                                ResultRes::Num([code]) => {
                                    result = Some(Err(ResponseError {
                                        code,
                                        message: String::from("deprecated error variant"),
                                    }))
                                }
                            }
                        }
                        f => {
                            return Err(serde::de::Error::unknown_field(
                                f,
                                &["jsonrpc", "id", "error", "result"],
                            ));
                        }
                    }
                }

                match (jsonrpc, id, result) {
                    (Some(jsonrpc), Some(id), Some(result)) => {
                        if jsonrpc != "2.0" {
                            return Err(serde::de::Error::invalid_value(
                                serde::de::Unexpected::Str(jsonrpc),
                                &"2.0",
                            ));
                        }

                        Ok(Self::Value { id, result })
                    }
                    _ => Err(serde::de::Error::missing_field("one of them")),
                }
            }
        }
        deserializer.deserialize_map(Visitor(core::marker::PhantomData))
    }
}

pub trait Responded<'de, I>: crate::request::Requested {
    type Response: Responsive<'de, I>;

    #[allow(async_fn_in_trait)]
    async fn request(
        self,
        writer: &mut [u8],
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
    >;
}

pub trait Responsive<'de, I>: Sized {
    type Output;
    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error>;
}

impl<'de, T, I: serde::Deserialize<'de>> Responsive<'de, I> for T
where
    T: serde::Deserialize<'de>,
{
    type Output = Self;
    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Response<Result<Self::Output, ResponseError>, I>, D::Error> {
        use serde::Deserialize;
        Response::<Result<Self::Output, ResponseError>, I>::deserialize(deserializer)
    }
}

mod res {
    macro_rules! response {
        ($name:ident { $($field:ident: $field_ty:ty),* }) => {
            #[derive(Debug)]
            pub struct $name {
                $(
                    pub $field : $field_ty,
                 )*
            }

            impl <'de> serde::de::Deserialize<'de> for $name {
                fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    paste::paste!{
                        #[derive(serde::Deserialize, Debug)]
                        struct [<$name Inner>]($($field_ty,)*);

                        impl From<[<$name Inner>]> for $name {
                            fn from(f: [<$name Inner>]) -> $name {
                                let [<$name Inner>] ($($field,)*) = f;

                                $name {
                                    $(
                                        $field,
                                     )*
                                }
                            }
                        }

                        let inner = [<$name Inner>]::deserialize(deserializer)?;
                        Ok(inner.into())
                    }
                }
            }
        }
    }
    pub(crate) use response;
}

#[derive(PartialEq, Eq, Debug, serde::Deserialize)]
pub struct NamedObject<T, N = String> {
    pub name: N,
    pub inner: T,
}

#[derive(PartialEq, Eq, Debug)]
pub struct NamedObjects<T, N = String> {
    pub(crate) inner: Vec<NamedObject<T, N>>,
}

impl<'de, T: serde::de::Deserialize<'de>, N: serde::de::Deserialize<'de>>
    serde::de::Deserialize<'de> for NamedObjects<T, N>
{
    fn deserialize<D: serde::de::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct NamedVisitor<U, V>(core::marker::PhantomData<(U, V)>);

        impl<'de, U: serde::de::Deserialize<'de>, M: serde::de::Deserialize<'de>>
            serde::de::Visitor<'de> for NamedVisitor<U, M>
        {
            type Value = NamedObjects<U, M>;

            fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
                formatter.write_str("NamedObject")
            }

            fn visit_map<V: serde::de::MapAccess<'de>>(
                self,
                mut map: V,
            ) -> Result<Self::Value, V::Error> {
                let mut objs = Vec::new();

                while let Some(key) = map.next_key::<M>()? {
                    let value = map.next_value()?;
                    objs.push(NamedObject {
                        name: key,
                        inner: value,
                    })
                }

                Ok(NamedObjects { inner: objs })
            }
        }
        deserializer.deserialize_map(NamedVisitor(core::marker::PhantomData))
    }
}

pub(crate) use res::response;

#[derive(serde::Deserialize)]
pub struct NamedResponse<T>(serde::de::IgnoredAny, pub(crate) T);

#[derive(serde::Deserialize, Debug)]
pub struct ListResult<T> {
    pub result: T,
}

#[derive(serde::Deserialize, Debug)]
pub struct ListResults<T> {
    pub results: T,
}

#[test]
fn named_objs() {
    #[derive(serde::Deserialize, Debug, PartialEq, Eq)]
    struct Response {
        id: u16,
        field: String,
    }

    let res = serde_json::json!({
        "a": {
            "id": 1,
            "field": "1",
        },
        "b": {
            "id": 2,
            "field": "2",
        }
    });

    let a = serde_json::from_value::<NamedObjects<Response>>(res).unwrap();

    assert_eq!(
        a,
        NamedObjects {
            inner: vec![
                NamedObject {
                    name: String::from("a"),
                    inner: Response {
                        id: 1,
                        field: String::from("1"),
                    }
                },
                NamedObject {
                    name: String::from("b"),
                    inner: Response {
                        id: 2,
                        field: String::from("2"),
                    }
                }
            ]
        }
    )
}
