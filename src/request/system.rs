use crate::request::{self, Request};
use crate::response;
const SUBSYSTEM: &'static str = "system";

// https://openwrt.org/docs/guide-developer/ubus/system
#[derive(serde::Deserialize, Debug)]
pub struct BoardInfo {
    pub kernel: String,
    pub hostname: String,
    pub system: String,
    pub model: String,
    pub board_name: String,
    pub rootfs_type: String,
    pub release: BoardRelease,
}

#[derive(serde::Deserialize, Debug)]
pub struct BoardRelease {
    pub distribution: String,
    pub version: String,
    pub revision: String,
    pub target: String,
    pub description: String,
}

pub struct B;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for B {
    type Output = BoardInfo;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<response::Response<Result<Self::Output, response::ResponseError>, I>, D::Error>
    {
        use serde::de::Deserialize;
        Ok(response::Response::<Result::<(u16, BoardInfo), response::ResponseError>, I>::deserialize(deserializer)?
            .map(|objs| {
                objs.1
            }))
    }
}

request::request!(SystemBoard {}, Request::CALL, SUBSYSTEM, "board", B);

#[derive(serde::Deserialize, Debug)]
pub struct SysInfo {
    pub localtime: u64,
    pub uptime: u64,
    pub load: LoadInfo,
    pub memory: MemoryInfo,
    pub root: RootInfo,
    pub tmp: TmpInfo,
    pub swap: SwapInfo,
}

// loads after 1min, 5min, & 15min
response!(LoadInfo {
    minute: u16,
    minute5: u16,
    minute16: u16
});

#[derive(serde::Deserialize, Debug)]
pub struct MemoryInfo {
    pub total: u32,
    pub free: u32,
    pub shared: u32,
    pub buffered: u32,
    pub available: u32,
    pub cached: u32,
}

#[derive(serde::Deserialize, Debug)]
pub struct RootInfo {
    pub total: u32,
    pub free: u32,
    pub used: u32,
    pub avail: u32,
}

#[derive(serde::Deserialize, Debug)]
pub struct TmpInfo {
    pub total: u32,
    pub free: u32,
    pub used: u32,
    pub avail: u32,
}

#[derive(serde::Deserialize, Debug)]
pub struct SwapInfo {
    pub total: u32,
    pub free: u32,
}

pub struct SI;

impl<'de, I: serde::Deserialize<'de>> crate::response::Responsive<'de, I> for SI {
    type Output = SysInfo;

    fn deserialize_into<D: serde::de::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<response::Response<Result<Self::Output, response::ResponseError>, I>, D::Error>
    {
        use serde::de::Deserialize;
        Ok(
            response::Response::<Result<(u16, SysInfo), response::ResponseError>, I>::deserialize(
                deserializer,
            )?
            .map(|objs| objs.1.into()),
        )
    }
}

request::request!(SystemInfo {}, Request::CALL, SUBSYSTEM, "info", SI);
request::request!(SystemReboot {}, Request::CALL, SUBSYSTEM, "reboot");
request::request!(SystemUpgrade {}, Request::CALL, SUBSYSTEM, "upgrade");
request::request!(
    SystemWatchdog {
        frequency: u32,
        timeout: u32,
        stop: bool,
        magicclose: bool
    },
    Request::CALL,
    SUBSYSTEM,
    "watchdog"
);
request::request!(
    SystemSignal {
        pid: u32,
        signum: u32
    },
    Request::CALL,
    SUBSYSTEM,
    "signal"
);
request::request!(SystemNandUpgrade{path: &'a str}, Request::CALL, SUBSYSTEM, "nandupgrade");
request::request!(SystemValidateImage{path: &'a str}, Request::CALL, SUBSYSTEM, "validate_firmware_image");
request::request!(SystemSysUpgrade{path: &'a str, force: bool, backup: &'a str, prefix: &'a str, command: &'a str}, Request::CALL, SUBSYSTEM, "sysupgrade");
