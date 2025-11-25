use crate::request::{self, Request};
const SUBSYSTEM: &'static str = "dhcp";

request::request!(
    DhcpIpv4Leases {},
    Request::CALL,
    SUBSYSTEM,
    "ipv4leases",
    serde_json::Value
);
request::request!(
    DhcpIpv6Leases {},
    Request::CALL,
    SUBSYSTEM,
    "ipv6leases",
    serde_json::Value
);
request::request!(DhcpAddLease{ip: &'a str, mac: &'a str, duid: &'a str, hostid: &'a str, leaseime: &'a str, name: &'a str}, Request::CALL, SUBSYSTEM, "add_lease");
