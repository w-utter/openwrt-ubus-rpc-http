use crate::request::{self, Request};
const SUBSYSTEM: &'static str = "file";

request::request!(FileRead{path: &'a str, base64: bool, ubus_rpc_session: &'a str}, Request::CALL, SUBSYSTEM, "read");
request::request!(FileWrite{path: &'a str, data: &'a str, append: bool, mode: u32, base64: bool, ubus_rpc_session: &'a str}, Request::CALL, SUBSYSTEM, "write");
request::request!(FileList{path: &'a str, ubus_rpc_session: &'a str}, Request::CALL, SUBSYSTEM, "list");
request::request!(FileStat{path: &'a str, ubus_rpc_session: &'a str}, Request::CALL, SUBSYSTEM, "stat");
request::request!(FileMd5{path: &'a str, ubus_rpc_session: &'a str}, Request::CALL, SUBSYSTEM, "md5");
request::request!(FileRemove{path: &'a str, ubus_rpc_session: &'a str}, Request::CALL, SUBSYSTEM, "remove");
request::request!(FileExec{command: &'a str, ubus_rpc_session: &'a str}, Request::CALL, SUBSYSTEM, "remove");
