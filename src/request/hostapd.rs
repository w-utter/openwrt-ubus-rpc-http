use crate::request::{self, Request};
const SUBSYSTEM: &'static str = "hostapd";

request::request!(HostApdConfigAdd{ iface: &'a str, config: &'a str}, Request::CALL, SUBSYSTEM, "config_add");
request::request!(HostApdConfigRemove{ iface: &'a str}, Request::CALL, SUBSYSTEM, "config_remove");
