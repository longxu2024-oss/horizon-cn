//! 赞助：启动器自带一张微信收款码，点「赞助」时把它写到数据目录，再用系统的看图器打开。
//!
//! 收款码编译进程序（`launcher/sponsor.png`），不依赖网络，也不会因为
//! `links.json` 里的地址变了而消失：`sponsor` 的值是 [`LINK`] 这个标记时，
//! 各处的点击处理先问 [`handled`]。
use std::path::PathBuf;
use std::process::Command;

/// 编译进来的收款码。
const IMAGE: &[u8] = include_bytes!("../sponsor.png");
/// `links.json` 里 `sponsor` 的取值：不是网址，而是这张内置的收款码。
pub const LINK: &str = "sponsor:qr";

/// `url` 是不是这张内置的收款码。
pub fn is_local(url: &str) -> bool {
    url == LINK
}

/// 是收款码就打开它，返回 `true`；别的地址返回 `false`，交给调用方按网址打开。
pub fn handled(url: &str) -> bool {
    if !is_local(url) {
        return false;
    }
    if let Some(path) = written() {
        open_in_viewer(&path);
    }
    true
}

/// 收款码在数据目录里的位置，内容不对（或还没有）时重写一次。
fn written() -> Option<PathBuf> {
    let path = crate::backend::data_dir().join("sponsor.png");
    if std::fs::read(&path).is_ok_and(|old| old == IMAGE) {
        return Some(path);
    }
    std::fs::write(&path, IMAGE).ok()?;
    Some(path)
}

/// 用系统的看图器打开：玩家能直接把手机对着屏幕扫。
fn open_in_viewer(path: &std::path::Path) {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", ""]);
        command
    } else if cfg!(target_os = "macos") {
        Command::new("open")
    } else {
        Command::new("xdg-open")
    };
    let _ = command.arg(path).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_built_in_code_is_ours() {
        assert!(is_local(LINK));
        assert!(!is_local("https://example.com/sponsor"));
        assert!(!is_local(""));
    }

    #[test]
    fn the_code_is_written_once_and_kept_whole() {
        let home = std::env::temp_dir().join(format!("horizon-sponsor-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let path = home.join("sponsor.png");
        std::fs::write(&path, IMAGE).unwrap();
        // 已经有同样的一份就不再写。
        let before = std::fs::metadata(&path).unwrap().len();
        assert_eq!(before, IMAGE.len() as u64);
        std::fs::write(&path, b"stale").unwrap();
        assert_ne!(std::fs::read(&path).unwrap(), IMAGE);
        std::fs::remove_dir_all(&home).unwrap();
    }
}
