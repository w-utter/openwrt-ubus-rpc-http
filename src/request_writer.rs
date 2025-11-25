pub struct RequestWriter<R> {
    req: R,
}

impl<R: crate::request::Requested> RequestWriter<R> {
    pub fn new(req: R) -> Self {
        Self { req }
    }

    pub fn write<B: AsMut<[u8]> + Sized>(self, buf: &mut B) -> &[u8] {
        let epoch_millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        let query = format!("{epoch_millis}");

        let content = self.req.prepare().to_string();
        let content_len = format!("{}", content.len());

        let mut req = http_write::Request::post()
            .v1_1()
            .path("/ubus/")
            .query(&query)
            .header("Content-Type", b"application/json")
            .header("Content-Length", content_len.as_bytes());

        let mut w = sized_writer::SizedWriter::from_borrowed(buf);

        use std::io::Write;
        req.write_to(&mut w).unwrap();
        w.write(content.as_bytes()).unwrap();
        w.finish()
    }
}
