use crate::request::{self, Request};
const SUBSYSTEM: &'static str = "log";

request::request!(
    LogRead {
        lines: u32,
        stream: bool,
        oneshot: bool
    },
    Request::CALL,
    SUBSYSTEM,
    "read"
);
request::request!(LogWrite{ event: &'a str }, Request::CALL, SUBSYSTEM, "write");
