//! horizonCE 自己的更新：读 GitHub 上 README 里的版本标记，比本机的新就问一句，然后从
//! GitHub Releases 多线程分段下载启动器，再把正在运行的 EXE 换掉并重启。
//!
//! GitHub 在国内常常很慢，所以每个请求都先直连，失败再走 GitHub 加速镜像（gh-proxy 一类）；
//! 下载按 HTTP Range 切成几段并行，和 Ghost Downloader 的做法一样。`HORIZON_LAUNCHER_NO_SELF_UPDATE`
//! 和开发构建都不跑它（[`crate::backend::self_update_allowed`]）。
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// 仓库：README 与 Releases 都在这里。
const REPO: &str = "longxu2024-oss/horizon-cn";
/// 读 README 的分支。
const BRANCH: &str = "main";
/// README 里的版本标记（`<!-- horizonce-version: 1.0.0 -->`）。
const MARKER: &str = "<!-- horizonce-version:";
/// Release 上启动器的文件名。
const ASSET: &str = "horizon-launcher.exe";
/// GitHub 加速镜像：前缀 + 完整 URL（gh-proxy 这一类）。
const MIRRORS: [&str; 3] = [
    "https://gh-proxy.com/",
    "https://ghfast.top/",
    "https://ghproxy.net/",
];
/// 分段下载的线程数：小文件不值得切太多段。
const THREADS: usize = 8;
/// 一段小于这个大小就没有意义，少开几个线程。
const LEAST_SEGMENT: u64 = 256 * 1024;

/// README 在 GitHub 上的地址。
fn readme_url() -> String {
    format!("https://raw.githubusercontent.com/{REPO}/{BRANCH}/README.md")
}

/// 最新一版启动器在 GitHub 上的地址（`latest` 指向最新的正式 Release）。
fn launcher_url() -> String {
    format!("https://github.com/{REPO}/releases/latest/download/{ASSET}")
}

/// 共用的一支 HTTP 代理：超时，失败快。
fn agent() -> &'static ureq::Agent {
    static AGENT: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(90))
            .timeout_connect(Duration::from_secs(15))
            .build()
    })
}

/// 先直连，再逐个镜像；返回第一个成功的响应体。
fn get(url: &str) -> Result<Vec<u8>, String> {
    let mut last = String::new();
    for full in candidates(url) {
        match agent().get(&full).call() {
            Ok(response) => {
                let mut body = Vec::new();
                return match response.into_reader().read_to_end(&mut body) {
                    Ok(_) => Ok(body),
                    Err(e) => {
                        last = format!("{full}: {e}");
                        continue;
                    }
                };
            }
            Err(e) => last = format!("{full}: {e}"),
        }
    }
    Err(last)
}

/// 直连的地址，然后是每个镜像的地址。
fn candidates(url: &str) -> impl Iterator<Item = String> + '_ {
    std::iter::once(url.to_owned())
        .chain(MIRRORS.iter().map(move |mirror| format!("{mirror}{url}")))
}

/// README 里写的版本，没有就是 None。
fn version_in(text: &str) -> Option<String> {
    let rest = text.split_once(MARKER)?.1;
    let value = rest.split_once("-->")?.0.trim();
    (!value.is_empty()).then(|| value.to_owned())
}

/// `1.0.0` 这样的版本，`v` 和 `horizonce-v` 前缀都接受。
fn parse_version(text: &str) -> Option<(u64, u64, u64)> {
    let text = text.trim();
    let text = text
        .strip_prefix("horizonce-v")
        .or_else(|| text.strip_prefix('v'))
        .unwrap_or(text);
    let mut parts = text.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

/// `remote` 是否比 `local` 新。
fn is_newer(remote: &str, local: &str) -> bool {
    match (parse_version(remote), parse_version(local)) {
        (Some(remote), Some(local)) => remote > local,
        _ => false,
    }
}

/// GitHub 上最新一版的版本号，读不到就是 None。
pub fn latest_version() -> Option<String> {
    version_in(&String::from_utf8(get(&readme_url()).ok()?).ok()?)
}

/// 文件的总字节数；镜像若不理 `Range`，就用 `Content-Length`。
fn content_length(url: &str) -> Result<u64, String> {
    let mut last = String::new();
    for full in candidates(url) {
        let Ok(response) = agent()
            .get(&full)
            .set("Range", "bytes=0-0")
            .call()
        else {
            last = format!("{full}: no answer");
            continue;
        };
        if let Some(total) = response
            .header("Content-Range")
            .and_then(|value| value.rsplit('/').next())
            .and_then(|total| total.trim().parse::<u64>().ok())
            .filter(|total| *total > 0)
        {
            return Ok(total);
        }
        if let Some(total) = response
            .header("Content-Length")
            .and_then(|value| value.parse::<u64>().ok())
            .filter(|total| *total > 1)
        {
            return Ok(total);
        }
        last = format!("{full}: no length");
    }
    Err(last)
}

/// 一段字节；直连失败换镜像，整段必须到齐。
fn segment(url: &str, from: u64, to: u64) -> Result<Vec<u8>, String> {
    let wanted = (to - from + 1) as usize;
    let mut last = String::new();
    for full in candidates(url) {
        let request = agent()
            .get(&full)
            .set("Range", &format!("bytes={from}-{to}"));
        let Ok(response) = request.call() else {
            last = format!("{full}: no answer");
            continue;
        };
        let mut body = Vec::with_capacity(wanted);
        if let Err(e) = response.into_reader().read_to_end(&mut body) {
            last = format!("{full}: {e}");
            continue;
        }
        if body.len() == wanted {
            return Ok(body);
        }
        last = format!("{full}: {} bytes, not {wanted}", body.len());
    }
    Err(last)
}

/// 多线程分段下载到 `dest`，返回写下的字节数。
fn download(url: &str, dest: &Path) -> Result<u64, String> {
    let total = content_length(url)?;
    let threads = ((total / LEAST_SEGMENT).max(1) as usize).min(THREADS);
    let each = total.div_ceil(threads as u64);
    let parts: Vec<Result<Vec<u8>, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|index| {
                let from = index as u64 * each;
                let to = ((index as u64 + 1) * each - 1).min(total - 1);
                scope.spawn(move || {
                    if from > to {
                        Ok(Vec::new())
                    } else {
                        segment(url, from, to)
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|_| Err("a download thread stopped".into()))
            })
            .collect()
    });
    let mut file = fs::File::create(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    for part in parts {
        file.write_all(&part?)
            .map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    file.flush().map_err(|e| format!("{}: {e}", dest.display()))?;
    drop(file);
    let length = fs::metadata(dest)
        .map_err(|e| format!("{}: {e}", dest.display()))?
        .len();
    if length != total {
        return Err(format!(
            "{}: {length} bytes, not the {total} GitHub lists",
            dest.display()
        ));
    }
    Ok(length)
}

/// 把新启动器放到本机 EXE 的位置，并启动它。正在运行的 EXE 在 Windows 上不能覆盖，但可以改名，
/// 所以先把旧的挪成 `<name>.exe.old`，新的放到原位，再启动新的、退出这一个。
fn take_over(new: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let retired = PathBuf::from(format!("{}.old", current.display()));
    let _ = fs::remove_file(&retired);
    fs::rename(&current, &retired).map_err(|e| format!("{}: {e}", current.display()))?;
    if let Err(e) = fs::rename(new, &current) {
        // 放不进去就把旧的放回来，别让玩家没有启动器。
        let _ = fs::rename(&retired, &current);
        return Err(format!("{}: {e}", current.display()));
    }
    // 新启动器在下次启动时把它删掉（`backend::remove_replaced_binaries`），这里先不管它。
    std::process::Command::new(&current)
        .spawn()
        .map_err(|e| format!("{}: {e}", current.display()))?;
    Ok(())
}

/// 问一句要不要更新。Windows 上是系统的对话框；其他地方没有可用的原生对话框，就不问。
fn ask(question: &str) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            MessageBoxW, IDYES, MB_ICONQUESTION, MB_YESNO,
        };
        let text: Vec<u16> = question.encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "horizonCE".encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: both strings are NUL-terminated and outlive the call; no window handle is needed.
        let answer = unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_YESNO | MB_ICONQUESTION,
            )
        };
        answer == IDYES
    }
    #[cfg(not(windows))]
    {
        let _ = question;
        false
    }
}

/// 告诉玩家一句话（下载失败之类）。
fn tell(message: &str) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK};
        let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "horizonCE".encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: as in `ask`.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONINFORMATION,
            );
        }
    }
    #[cfg(not(windows))]
    eprintln!("{message}");
}

/// 检查、询问、下载、替换；返回是否已经把新启动器换上（换上了调用方就该退出）。
pub fn update_now(current: &str) -> Result<bool, String> {
    let Some(remote) = latest_version() else {
        return Ok(false);
    };
    if !is_newer(&remote, current) {
        return Ok(false);
    }
    let question = format!(
        "发现新版本 horizonCE {remote}（当前 {current}）。\n\n现在下载并更新吗？"
    );
    if !ask(&question) {
        return Ok(false);
    }
    let url = launcher_url();
    // 先落在旧启动器旁边：跨磁盘的改名会失败，同一目录里不会。
    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let staged = current_exe.with_file_name("horizon-launcher.new.exe");
    if let Err(e) = download(&url, &staged) {
        let _ = fs::remove_file(&staged);
        tell(&format!("更新下载失败：{e}\n\n可以到 GitHub 的 Releases 页面手动下载。"));
        return Err(e);
    }
    if let Err(e) = take_over(&staged) {
        let _ = fs::remove_file(&staged);
        tell(&format!("更新没能替换旧文件：{e}"));
        return Err(e);
    }
    Ok(true)
}

/// 在后台线程里看有没有新版本；有就问一句，玩家同意就下载、替换并重启。
///
/// 等几秒再问，免得窗口还没画出来对话框就弹在桌面上。
pub fn check_in_background() {
    if !crate::backend::self_update_allowed() {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("horizonCE update".into())
        .spawn(|| {
            std::thread::sleep(Duration::from_secs(4));
            // 上次更新换下来的旧文件：能删就删。
            if let Ok(current) = std::env::current_exe() {
                let _ = fs::remove_file(PathBuf::from(format!("{}.old", current.display())));
            }
            match update_now(crate::backend::VERSION) {
                Ok(true) => std::process::exit(0),
                Ok(false) => {}
                // 失败已经告诉过玩家了，这里只留一行日志。
                Err(e) => eprintln!("horizonCE update: {e}"),
            }
        });
    if let Err(e) = spawned {
        eprintln!("horizonCE update: could not start the check: {e}");
    }
}

/// 更新文件被换下来后在旁边留下的名字，下次启动时删掉用。
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_readme_marker_gives_the_version() {
        let text = "# horizonCE\n\n<!-- horizonce-version: 1.2.3 -->\n\ntext";
        assert_eq!(version_in(text).as_deref(), Some("1.2.3"));
        assert_eq!(version_in("no marker here"), None);
        assert_eq!(version_in("<!-- horizonce-version: -->"), None);
    }

    #[test]
    fn versions_compare_numerically_not_as_text() {
        assert!(is_newer("1.0.10", "1.0.9"));
        assert!(is_newer("1.1.0", "1.0.99"));
        assert!(!is_newer("1.0.0", "1.0.0"));
        assert!(!is_newer("0.9.9", "1.0.0"));
        assert!(is_newer("horizonce-v2.0.0", "1.9.9"));
        // 读不懂的版本不算新版本，免得把启动器换成一个不如现在的。
        assert!(!is_newer("latest", "1.0.0"));
        assert_eq!(parse_version("v1.2"), Some((1, 2, 0)));
    }

    #[test]
    fn every_request_tries_the_mirrors_too() {
        let urls: Vec<String> = candidates("https://github.com/a/b").collect();
        assert_eq!(urls.len(), MIRRORS.len() + 1);
        assert_eq!(urls[0], "https://github.com/a/b");
        assert!(urls[1].ends_with("https://github.com/a/b"));
    }
}
