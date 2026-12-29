#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use base64::Engine;
use regex::Regex;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

const SEED_LATEX_DIFF: &str = include_str!("../../html/latex-diff.html");
const SEED_MEDITATION_ORB: &str = include_str!("../../html/meditation-orb.html");
const SEED_CYBER_BLESSING: &str = include_str!("../../html/cyber-blessing.html");
const SEED_XINAN_NEWS: &str = include_str!("../../html/xinan-evening-news.html");
const SEED_RESEARCH_BRIEFING: &str = include_str!("../../html/research-briefing.html");
const SEED_CALL_FOR_RANDOM: &str = include_str!("../../html/call-for-random.html");
const SEED_WAITING_LOUNGE: &str = include_str!("../../html/waiting-lounge.html");
const SEED_HUMAN_BENCHMARK: &str = include_str!("../../html/human-benchmark.html");
const SEED_ACADEMIC_SHRINE: &str = include_str!("../../html/academic-shrine.html");
const SEED_BIB_DIFF: &str = include_str!("../../html/bib-diff.html");

#[derive(Debug, Serialize)]
pub struct ToolMeta {
    pub id: String,
    pub filename: String,
    pub title: String,
    pub subtitle: String,
    pub icon: Option<String>,
    pub modified_ms: u128,
}

/// 返回用户数据下的工具目录：~/Library/Application Support/Wallet/tools
fn tools_dir() -> Result<PathBuf, String> {
    let base = dirs::data_dir()
        .ok_or_else(|| "无法定位系统 Application Support 目录".to_string())?;
    let dir = base.join("Wallet").join("tools");
    if !dir.exists() {
        fs::create_dir_all(&dir).map_err(|e| format!("创建工具目录失败: {e}"))?;
    }
    ensure_seeded(&dir);
    Ok(dir)
}

/// 首次启动或版本新增内置工具时自动放入用户目录，之后可自由增删改
fn ensure_seeded(dir: &Path) {
    let v1 = dir.join(".seeded_v1");
    if !v1.exists() {
        let target = dir.join("latex-diff.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_LATEX_DIFF);
        }
        let _ = fs::write(&v1, "1");
    }

    let v2 = dir.join(".seeded_v2");
    if !v2.exists() {
        let target = dir.join("meditation-orb.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_MEDITATION_ORB);
        }
        let _ = fs::write(&v2, "1");
    }

    let v3 = dir.join(".seeded_v3");
    if !v3.exists() {
        let target = dir.join("cyber-blessing.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_CYBER_BLESSING);
        }
        let _ = fs::write(&v3, "1");
    }

    let v4 = dir.join(".seeded_v4");
    if !v4.exists() {
        let target = dir.join("xinan-evening-news.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_XINAN_NEWS);
        }
        let _ = fs::write(&v4, "1");
    }

    let v5 = dir.join(".seeded_v5");
    if !v5.exists() {
        let target = dir.join("research-briefing.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_RESEARCH_BRIEFING);
        }
        let _ = fs::write(&v5, "1");
    }

    let v6 = dir.join(".seeded_v6");
    if !v6.exists() {
        let target = dir.join("call-for-random.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_CALL_FOR_RANDOM);
        }
        let _ = fs::write(&v6, "1");
    }

    let v7 = dir.join(".seeded_v7");
    if !v7.exists() {
        let target = dir.join("waiting-lounge.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_WAITING_LOUNGE);
        }
        let _ = fs::write(&v7, "1");
    }

    let v8 = dir.join(".seeded_v8");
    if !v8.exists() {
        let target = dir.join("human-benchmark.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_HUMAN_BENCHMARK);
        }
        let _ = fs::write(&v8, "1");
    }

    let v10 = dir.join(".seeded_v10");
    if !v10.exists() {
        let target = dir.join("academic-shrine.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_ACADEMIC_SHRINE);
        }
        let _ = fs::write(&v10, "1");
    }

    let v11 = dir.join(".seeded_v11");
    if !v11.exists() {
        let target = dir.join("bib-diff.html");
        if !target.exists() {
            let _ = fs::write(&target, SEED_BIB_DIFF);
        }
        let _ = fs::write(&v11, "1");
    }
}

fn sanitize_html_filename(raw: &str) -> Result<String, String> {
    let base_name = Path::new(raw)
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "无效的文件名".to_string())?
        .trim();

    if base_name.is_empty() || base_name.starts_with('.') {
        return Err("文件名不能为空或以点开头".to_string());
    }

    let cleaned: String = base_name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();

    let lower = cleaned.to_lowercase();
    if lower.ends_with(".html") || lower.ends_with(".htm") {
        Ok(cleaned)
    } else {
        Ok(format!("{cleaned}.html"))
    }
}

fn resolve_tool_path(id: &str) -> Result<PathBuf, String> {
    if id.contains('/') || id.contains('\\') || id.contains("..") || id.starts_with('.') {
        return Err("非法的工具标识".to_string());
    }
    let dir = tools_dir()?;
    let path = dir.join(id);
    if !path.is_file() {
        return Err(format!("找不到工具文件: {id}"));
    }
    Ok(path)
}

fn decode_basic_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
}

/// 从 HTML 头部提取 <title>、<meta name="description"> 与 <link rel="icon" href="...">
/// 注意：正确区分双引号与单引号包裹的属性值，支持内部带单引号的 SVG Data URI
fn extract_html_meta(filename: &str, html: &str) -> (String, String, Option<String>) {
    static RE_TITLE: OnceLock<Regex> = OnceLock::new();
    static RE_LINK_TAG: OnceLock<Regex> = OnceLock::new();
    static RE_META_TAG: OnceLock<Regex> = OnceLock::new();
    static RE_ATTR: OnceLock<Regex> = OnceLock::new();

    let re_title = RE_TITLE.get_or_init(|| {
        Regex::new(r"(?is)<title(?:\s[^>]*)?>(.*?)</title>").unwrap()
    });
    let re_link = RE_LINK_TAG.get_or_init(|| {
        Regex::new(r"(?is)<link\s[^>]*>").unwrap()
    });
    let re_meta = RE_META_TAG.get_or_init(|| {
        Regex::new(r"(?is)<meta\s[^>]*>").unwrap()
    });
    let re_attr = RE_ATTR.get_or_init(|| {
        Regex::new(r#"([a-zA-Z_:][-a-zA-Z0-9_:.]*)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'=<>`]+))"#).unwrap()
    });

    // 仅扫描前 64KB 即可覆盖 <head>，保证大体积单文件 HTML 也极速响应
    let head_slice = match html.char_indices().nth(65536) {
        Some((idx, _)) => &html[..idx],
        None => html,
    };

    let parse_attrs = |tag: &str| -> Vec<(String, String)> {
        re_attr
            .captures_iter(tag)
            .map(|cap| {
                let key = cap[1].to_lowercase();
                let val = cap
                    .get(2)
                    .or_else(|| cap.get(3))
                    .or_else(|| cap.get(4))
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default();
                (key, val)
            })
            .collect()
    };

    let stem = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(filename);

    let raw_title = re_title
        .captures(head_slice)
        .and_then(|c| c.get(1))
        .map(|m| decode_basic_entities(m.as_str().trim()))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| stem.to_string());

    // 若标题形如 "LaTeX 改动对比 — 可视化 diff"，自动拆分为主标题和副标题
    let mut title = raw_title.clone();
    let mut subtitle = String::new();
    for sep in [" — ", " - ", " | ", " · "] {
        if let Some((left, right)) = raw_title.split_once(sep) {
            let l = left.trim();
            let r = right.trim();
            if !l.is_empty() && !r.is_empty() {
                title = l.to_string();
                subtitle = r.to_string();
                break;
            }
        }
    }

    // 检查可选的 <meta name="description"> 或 <meta name="wallet-subtitle">
    for m in re_meta.find_iter(head_slice) {
        let attrs = parse_attrs(m.as_str());
        let name = attrs
            .iter()
            .find(|(k, _)| k == "name")
            .map(|(_, v)| v.to_lowercase());
        let content = attrs
            .iter()
            .find(|(k, _)| k == "content")
            .map(|(_, v)| decode_basic_entities(v.trim()));
        if let (Some(n), Some(c)) = (name, content) {
            if !c.is_empty() && (n == "wallet-subtitle" || (n == "description" && subtitle.is_empty())) {
                subtitle = c;
            }
        }
    }

    // 提取 <link rel="icon" href="...">
    let mut icon: Option<String> = None;
    for m in re_link.find_iter(head_slice) {
        let attrs = parse_attrs(m.as_str());
        let is_icon = attrs.iter().any(|(k, v)| {
            k == "rel" && v.to_lowercase().split_whitespace().any(|t| t == "icon")
        });
        if is_icon {
            if let Some((_, href)) = attrs.iter().find(|(k, _)| k == "href") {
                let h = href.trim();
                if h.starts_with("data:") || h.starts_with("http://") || h.starts_with("https://") {
                    icon = Some(h.to_string());
                    break;
                }
            }
        }
    }

    (title, subtitle, icon)
}

#[tauri::command]
fn list_tools() -> Result<Vec<ToolMeta>, String> {
    let dir = tools_dir()?;
    let entries = fs::read_dir(&dir).map_err(|e| format!("读取目录失败: {e}"))?;

    let mut list = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if fname.starts_with('.') {
            continue;
        }
        let lower = fname.to_lowercase();
        if !(lower.ends_with(".html") || lower.ends_with(".htm")) {
            continue;
        }

        let html = match fs::read_to_string(&path) {
            Ok(s) => s,
            Err(_) => continue,
        };
        let (title, subtitle, icon) = extract_html_meta(fname, &html);
        let modified_ms = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_millis())
            .unwrap_or(0);

        list.push(ToolMeta {
            id: fname.to_string(),
            filename: fname.to_string(),
            title,
            subtitle,
            icon,
            modified_ms,
        });
    }

    list.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    Ok(list)
}

#[tauri::command]
fn read_tool_html(id: String) -> Result<String, String> {
    let path = resolve_tool_path(&id)?;
    fs::read_to_string(&path).map_err(|e| format!("读取 HTML 失败: {e}"))
}

#[tauri::command]
fn import_html_content(filename: String, content: String) -> Result<String, String> {
    let safe_name = sanitize_html_filename(&filename)?;
    let dir = tools_dir()?;
    let target = dir.join(&safe_name);
    fs::write(&target, content).map_err(|e| format!("保存 HTML 文件失败: {e}"))?;
    Ok(safe_name)
}

#[tauri::command]
async fn pick_and_import_tools() -> Result<Vec<String>, String> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("选择要加入 Wallet 的单文件 HTML")
        .add_filter("HTML 单文件工具", &["html", "htm"])
        .pick_files()
        .await;

    let Some(files) = picked else {
        return Ok(Vec::new());
    };

    let dir = tools_dir()?;
    let mut imported = Vec::new();
    for handle in files {
        let src = handle.path();
        let raw_name = src
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("tool.html");
        let safe_name = sanitize_html_filename(raw_name)?;
        let dst = dir.join(&safe_name);
        fs::copy(src, &dst).map_err(|e| format!("复制文件 {raw_name} 失败: {e}"))?;
        imported.push(safe_name);
    }
    Ok(imported)
}

#[tauri::command]
fn delete_tool(id: String) -> Result<(), String> {
    let path = resolve_tool_path(&id)?;
    fs::remove_file(&path).map_err(|e| format!("删除文件失败: {e}"))
}

#[tauri::command]
fn open_tools_dir() -> Result<(), String> {
    let dir = tools_dir()?;
    #[cfg(target_os = "macos")]
    let mut cmd = Command::new("open");
    #[cfg(target_os = "windows")]
    let mut cmd = Command::new("explorer");
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let mut cmd = Command::new("xdg-open");

    cmd.arg(&dir)
        .spawn()
        .map_err(|e| format!("打开本地工具目录失败: {e}"))?;
    Ok(())
}

#[tauri::command]
async fn save_exported_file(filename: String, base64_data: String) -> Result<Option<String>, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(base64_data.trim())
        .map_err(|e| format!("解析导出数据失败: {e}"))?;

    let safe_default = Path::new(&filename)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("export.txt");

    let picked = rfd::AsyncFileDialog::new()
        .set_title("保存导出文件")
        .set_file_name(safe_default)
        .save_file()
        .await;

    let Some(handle) = picked else {
        return Ok(None);
    };

    let dst = handle.path();
    fs::write(dst, &bytes).map_err(|e| format!("写入导出文件失败: {e}"))?;
    Ok(Some(dst.display().to_string()))
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            list_tools,
            read_tool_html,
            import_html_content,
            pick_and_import_tools,
            delete_tool,
            open_tools_dir,
            save_exported_file,
        ])
        .run(tauri::generate_context!())
        .expect("启动 Wallet 失败");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_latex_diff_metadata_without_modification() {
        let (title, subtitle, icon) = extract_html_meta("latex-diff.html", SEED_LATEX_DIFF);
        assert_eq!(title, "LaTeX 改动对比");
        assert_eq!(subtitle, "可视化 diff");
        let icon_uri = icon.expect("应识别出内置 SVG data URI 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_meditation_orb_metadata() {
        let (title, subtitle, icon) = extract_html_meta("meditation-orb.html", SEED_MEDITATION_ORB);
        assert_eq!(title, "发光小球冥想");
        assert_eq!(subtitle, "专注力倒计时训练");
        let icon_uri = icon.expect("应识别出发光小球 SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_cyber_blessing_metadata() {
        let (title, subtitle, icon) = extract_html_meta("cyber-blessing.html", SEED_CYBER_BLESSING);
        assert_eq!(title, "电子祈福");
        assert_eq!(subtitle, "电子木鱼与敬香祈愿");
        let icon_uri = icon.expect("应识别出电子祈福 SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_xinan_news_metadata() {
        let (title, subtitle, icon) = extract_html_meta("xinan-evening-news.html", SEED_XINAN_NEWS);
        assert_eq!(title, "新安晚报");
        assert_eq!(subtitle, "每日早六点定版新闻纸");
        let icon_uri = icon.expect("应识别出新安晚报 SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_research_briefing_metadata() {
        let (title, subtitle, icon) = extract_html_meta("research-briefing.html", SEED_RESEARCH_BRIEFING);
        assert_eq!(title, "科研早报");
        assert_eq!(subtitle, "大模型·智能体·人机交互专刊");
        let icon_uri = icon.expect("应识别出科研早报 SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_call_for_random_metadata() {
        let (title, subtitle, icon) = extract_html_meta("call-for-random.html", SEED_CALL_FOR_RANDOM);
        assert_eq!(title, "Call for Random");
        assert_eq!(subtitle, "随机数·硬币·答案之书·骰子");
        let icon_uri = icon.expect("应识别出 Call for Random 骰子 SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_waiting_lounge_metadata() {
        let (title, subtitle, icon) = extract_html_meta("waiting-lounge.html", SEED_WAITING_LOUNGE);
        assert_eq!(title, "Waiting Lounge");
        assert_eq!(subtitle, "等 AI 候机室");
        let icon_uri = icon.expect("应识别出 Waiting Lounge SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_human_benchmark_metadata() {
        let (title, subtitle, icon) = extract_html_meta("human-benchmark.html", SEED_HUMAN_BENCHMARK);
        assert_eq!(title, "Human Benchmark");
        assert_eq!(subtitle, "八项人类认知与反应基准");
        let icon_uri = icon.expect("应识别出 Human Benchmark 闪电 SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_academic_shrine_metadata() {
        let (title, subtitle, icon) = extract_html_meta("academic-shrine.html", SEED_ACADEMIC_SHRINE);
        assert_eq!(title, "电子佛龛");
        assert_eq!(subtitle, "顶会·主编·审稿人祈福殿");
        let icon_uri = icon.expect("应识别出电子佛龛 SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }

    #[test]
    fn parses_bib_diff_metadata() {
        let (title, subtitle, icon) = extract_html_meta("bib-diff.html", SEED_BIB_DIFF);
        assert_eq!(title, "BibTeX 改动对比");
        assert_eq!(subtitle, "文献条目级 diff");
        let icon_uri = icon.expect("应识别出 BibTeX 改动对比 @ SVG 图标");
        assert!(icon_uri.starts_with("data:image/svg+xml,"));
        assert!(icon_uri.ends_with("%3C/svg%3E"));
    }
}

