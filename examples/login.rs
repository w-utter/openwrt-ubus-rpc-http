fn main() {
    use openwrt_ubus_rpc_http::{Request, Responded, luci};
    smol::block_on(async {
        // default username and password
        let username = "root";
        let password = "";

        let host = "192.168.100.1:80";

        let mut buf = [0u8; 1024];
        let mut stream = async_std::net::TcpStream::connect(host).await.unwrap();

        let login = openwrt_ubus_rpc_http::session::login(username, password, 0)
            .request(&mut buf, &mut stream)
            .await
            .unwrap()
            .result
            .unwrap();

        println!("user login: {login:?}");

        let token = &login.ubus_rpc_session;

        println!("token: {token:?}");

        let list_res = openwrt_ubus_rpc_http::session::list(1)
            .request(&mut buf, &mut stream)
            .await;
        println!("response: {list_res:?}");

        let req =
            Request::new(&token, 10).into_luci_realtime_stats(luci::StatMode::Load, Some("eth0"));
        let connections = req.request(&mut buf, &mut stream).await.unwrap();
        println!("connections: {connections:?}");
    });
}
