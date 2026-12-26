//! 下载源：自动（按网络情况挑官方或 BMCLAPI）、官方（Mojang、Fabric、Forge）或国内镜像 BMCLAPI。
//!
//! 镜像只换地址，不换文件：每个文件仍按 Mojang 给出的 sha1 与大小校验，路径也保持原样。
//! `Settings::download_source` 记住玩家的选择，`Downloads` 在每次请求前经过 [`url`]。
//!
//! 自动就是一个短超时的探测：能连上 Mojang 的版本清单就用官方，连不上（国内常见）就用
//! BMCLAPI。探测在后台线程里跑，不挡窗口；出结果之前按 BMCLAPI 走——在国内它是唯一能用的一条。
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::Duration;

/// BMCLAPI 的地址（bangbang93 维护的 Minecraft 国内镜像）。
pub const BMCLAPI: &str = "https://bmclapi2.bangbang93.com";

/// 探测官方源用的地址：Mojang 的版本清单，小、快、所有版本都从这里开始。
const OFFICIAL_PROBE: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

/// 探测的超时：超过这个时间还没连上，就当官方源不可用。
const PROBE_TIMEOUT: Duration = Duration::from_millis(1500);

/// 从哪里下载 Minecraft 的文件。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DownloadSource {
    /// 自动：先探测官方源，通则用官方，不通则用 BMCLAPI。
    #[default]
    Auto,
    /// Mojang、Fabric 与 Forge 的官方地址。
    Official,
    /// 国内镜像 BMCLAPI：同样的文件，从国内的服务器取。
    Bmclapi,
}

impl DownloadSource {
    pub const ALL: [DownloadSource; 3] = [Self::Auto, Self::Official, Self::Bmclapi];

    /// 存进 `settings.json` 和命令行里的名字。
    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Official => "official",
            Self::Bmclapi => "bmclapi",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" | "automatic" => Some(Self::Auto),
            "official" | "mojang" | "default" => Some(Self::Official),
            "bmclapi" | "mirror" | "cn" | "china" => Some(Self::Bmclapi),
            _ => None,
        }
    }

    /// 手动选择的两项；`Auto` 自己不在其中。
    pub fn manual(self) -> Option<Self> {
        match self {
            Self::Official | Self::Bmclapi => Some(self),
            Self::Auto => None,
        }
    }
}

/// 存下的选择（可能是 `Auto`）。
static CONFIGURED: AtomicU8 = AtomicU8::new(0);
/// `Auto` 的探测结果：0 还没探测完，1 官方可达，2 官方不可达。
static AUTO: AtomicU8 = AtomicU8::new(0);
static PROBING: AtomicBool = AtomicBool::new(false);

fn index(source: DownloadSource) -> u8 {
    DownloadSource::ALL
        .iter()
        .position(|s| *s == source)
        .unwrap_or(0) as u8
}

/// 从现在起用 `source` 下载；选自动会重新探测一次网络。
pub fn set(source: DownloadSource) {
    CONFIGURED.store(index(source), Ordering::Relaxed);
    if source == DownloadSource::Auto {
        AUTO.store(0, Ordering::Relaxed);
        probe();
    } else {
        // 手动选择不需要探测，但把上一次的结论清掉，免得回头切回自动时用旧结果。
        AUTO.store(0, Ordering::Relaxed);
    }
}

/// 玩家存下的选择，`Auto` 表示按网络自动挑。
pub fn configured() -> DownloadSource {
    DownloadSource::ALL[CONFIGURED.load(Ordering::Relaxed) as usize % DownloadSource::ALL.len()]
}

/// 自动模式的探测结果：`Some(true)` 官方可达，`Some(false)` 官方不可达，`None` 还在探测。
pub fn auto_official() -> Option<bool> {
    match AUTO.load(Ordering::Relaxed) {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// 真正会用的源：手动选择原样返回，自动按探测结果挑；探测完之前先用 BMCLAPI。
pub fn current() -> DownloadSource {
    match configured() {
        DownloadSource::Auto => match auto_official() {
            Some(true) => DownloadSource::Official,
            _ => DownloadSource::Bmclapi,
        },
        manual => manual,
    }
}

/// 后台探测官方源是否可达；已经在探测就不重复开线程。
pub fn probe() {
    if PROBING.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(|| {
        let reachable = ureq::AgentBuilder::new()
            .timeout_connect(PROBE_TIMEOUT)
            .timeout(PROBE_TIMEOUT)
            .build()
            .get(OFFICIAL_PROBE)
            .call()
            .is_ok();
        AUTO.store(if reachable { 1 } else { 2 }, Ordering::Relaxed);
        PROBING.store(false, Ordering::Relaxed);
    });
}

/// `settings.json` 只在不是默认（自动）时写这个键。
pub fn is_default(source: &DownloadSource) -> bool {
    *source == DownloadSource::Auto
}

/// `url` 在当前下载源下的地址：走镜像时换成 BMCLAPI 的对应地址，其他地址原样返回。
pub fn url(url: &str) -> String {
    if current() != DownloadSource::Bmclapi {
        return url.to_owned();
    }
    mirrored(url).unwrap_or_else(|| url.to_owned())
}

/// 官方地址对应的 BMCLAPI 地址；镜像不提供的（如 Java 运行时）返回 `None`。
pub fn mirrored(url: &str) -> Option<String> {
    const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
    if url == MANIFEST {
        return Some(format!("{BMCLAPI}/mc/game/version_manifest_v2.json"));
    }
    // 版本文件：https://piston-meta.mojang.com/v1/packages/<sha1>/<version>.json
    // 同一路径下的 `34.json` 是资产索引，BMCLAPI 没有对应的 `/version/34/json`（会 404），
    // 所以只镜像名字不是纯数字的那些（版本号总带点字母或点）。
    if let Some(rest) = url.strip_prefix("https://piston-meta.mojang.com/v1/packages/") {
        let version = rest.rsplit('/').next()?.strip_suffix(".json")?;
        if version.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        return Some(format!("{BMCLAPI}/version/{version}/json"));
    }
    for (official, mirror) in [
        ("https://libraries.minecraft.net/", "/maven/"),
        ("https://resources.download.minecraft.net/", "/assets/"),
        ("https://meta.fabricmc.net/", "/fabric-meta/"),
        ("https://maven.minecraftforge.net/", "/maven/"),
    ] {
        if let Some(rest) = url.strip_prefix(official) {
            return Some(format!("{BMCLAPI}{mirror}{rest}"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mirror_keeps_every_path_it_can_serve() {
        let paired = [
            (
                "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json",
                "https://bmclapi2.bangbang93.com/mc/game/version_manifest_v2.json",
            ),
            (
                "https://piston-meta.mojang.com/v1/packages/abc/26.3.json",
                "https://bmclapi2.bangbang93.com/version/26.3/json",
            ),
            (
                "https://libraries.minecraft.net/com/google/guava/guava/1/guava-1.jar",
                "https://bmclapi2.bangbang93.com/maven/com/google/guava/guava/1/guava-1.jar",
            ),
            (
                "https://resources.download.minecraft.net/aa/bb",
                "https://bmclapi2.bangbang93.com/assets/aa/bb",
            ),
            (
                "https://meta.fabricmc.net/v2/versions/loader",
                "https://bmclapi2.bangbang93.com/fabric-meta/v2/versions/loader",
            ),
            (
                "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml",
                "https://bmclapi2.bangbang93.com/maven/net/minecraftforge/forge/maven-metadata.xml",
            ),
        ];
        for (official, mirrored_url) in paired {
            assert_eq!(mirrored(official).as_deref(), Some(mirrored_url));
        }
        // 镜像不提供的地址原样保留。
        assert_eq!(
            mirrored("https://launchermeta.mojang.com/v1/products/java-runtime/x/all.json"),
            None
        );
        assert_eq!(mirrored("https://github.com/horizon-rust/horizon"), None);
    }

    #[test]
    fn the_asset_index_is_never_sent_to_the_version_path() {
        // 资产索引与版本文件同在一个路径下，但 BMCLAPI 的 `/version/34/json` 是 404：
        // 镜像改写只能用在版本号上，纯数字的文件名要留给官方服务器。
        assert_eq!(
            mirrored(
                "https://piston-meta.mojang.com/v1/packages/e787e8afd149a4cefa89d341b91f5aed8f5d93a0/34.json"
            ),
            None
        );
        assert!(mirrored("https://piston-meta.mojang.com/v1/packages/abc/1.21.4.json").is_some());
    }

    #[test]
    fn the_download_source_switches_the_addresses() {
        let link = "https://libraries.minecraft.net/a.jar";
        set(DownloadSource::Official);
        assert_eq!(current(), DownloadSource::Official);
        assert_eq!(url(link), link);
        set(DownloadSource::Bmclapi);
        assert!(url(link).starts_with(BMCLAPI));
        set(DownloadSource::Auto);
    }
}
