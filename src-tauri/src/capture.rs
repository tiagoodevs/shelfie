use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::{self, Command},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use ashpd::desktop::screenshot::Screenshot;
use image::{
    DynamicImage, ExtendedColorType, ImageEncoder,
    codecs::{jpeg::JpegEncoder, webp::WebPEncoder},
};
use serde::Deserialize;
use tauri::{AppHandle, Manager};

use crate::{
    captures::{self, CaptureSummary},
    error::{AppError, AppResult},
    settings::{self, ImageFormat as OutputFormat},
};

const MAIN_WINDOW: &str = "main";
const HIDE_DELAY: Duration = Duration::from_millis(300);
const MAX_NAME_ATTEMPTS: u32 = 1000;
const NIRI_SELECTION_TIMEOUT: Duration = Duration::from_secs(30);
const NIRI_POLL_INTERVAL: Duration = Duration::from_millis(200);
const NIRI_WRITE_SETTLE: Duration = Duration::from_millis(200);

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CaptureMode {
    Fullscreen,
    Interactive,
}

pub async fn take(app: AppHandle, mode: CaptureMode) -> AppResult<CaptureSummary> {
    let settings = settings::load(&app)?;

    let window = app.get_webview_window(MAIN_WINDOW);
    if let Some(window) = &window {
        let _ = window.hide();
    }
    tauri::async_runtime::spawn_blocking(|| thread::sleep(HIDE_DELAY))
        .await
        .map_err(AppError::platform)?;
    let temporary = uses_niri_selector(mode);
    let source = request_screenshot(mode).await;
    if let Some(window) = &window {
        let _ = window.show();
        let _ = window.set_focus();
    }
    let source = source?;

    tauri::async_runtime::spawn_blocking(move || {
        let saved = save(&settings, &source);
        if temporary {
            let _ = fs::remove_file(&source);
        }
        let id = saved?;
        if settings.after_capture.copy_to_clipboard {
            captures::copy_to_clipboard(&app, &id)?;
        }
        captures::summary(&app, &id)
    })
    .await
    .map_err(AppError::platform)?
}

fn uses_niri_selector(mode: CaptureMode) -> bool {
    matches!(mode, CaptureMode::Interactive) && env::var_os("NIRI_SOCKET").is_some()
}

async fn request_screenshot(mode: CaptureMode) -> AppResult<PathBuf> {
    if uses_niri_selector(mode) {
        return niri_area_screenshot().await;
    }
    let interactive = matches!(mode, CaptureMode::Interactive);
    let response = Screenshot::request()
        .interactive(interactive)
        .modal(true)
        .send()
        .await
        .map_err(AppError::platform)?
        .response()
        .map_err(AppError::platform)?;
    file_uri_to_path(response.uri().as_str())
}

async fn niri_area_screenshot() -> AppResult<PathBuf> {
    tauri::async_runtime::spawn_blocking(|| {
        let source =
            env::temp_dir().join(format!("shelfie-{}-{}.png", process::id(), unix_seconds()));
        let status = Command::new("niri")
            .args(["msg", "action", "screenshot", "--path"])
            .arg(&source)
            .status()
            .map_err(|err| AppError::io("Could not run niri", err))?;
        if !status.success() {
            return Err(AppError::platform(
                "niri could not start the area screenshot",
            ));
        }
        wait_for_niri_capture(source)
    })
    .await
    .map_err(AppError::platform)?
}

fn wait_for_niri_capture(source: PathBuf) -> AppResult<PathBuf> {
    let deadline = Instant::now() + NIRI_SELECTION_TIMEOUT;
    while Instant::now() < deadline {
        if source.exists() {
            thread::sleep(NIRI_WRITE_SETTLE);
            return Ok(source);
        }
        thread::sleep(NIRI_POLL_INTERVAL);
    }
    Err(AppError::platform(
        "No area was captured. The selection was cancelled or timed out.",
    ))
}

fn save(settings: &settings::Settings, source: &Path) -> AppResult<String> {
    let general = &settings.general;
    let dir = PathBuf::from(&general.save_directory);
    fs::create_dir_all(&dir)
        .map_err(|err| AppError::io("Could not create the captures folder", err))?;

    let extension = extension_of(general.format);
    let now = unix_seconds();
    let target = unique_target(&dir, &general.filename_pattern, extension, now)?;

    let image = image::open(source)
        .map_err(|err| AppError::io("Could not decode the screenshot", io::Error::other(err)))?;
    if let Err(err) = encode(&image, &target, general.format, general.quality) {
        let _ = fs::remove_file(&target);
        return Err(err);
    }

    target
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| AppError::platform("Capture file name is not valid UTF-8"))
}

fn encode(image: &DynamicImage, target: &Path, format: OutputFormat, quality: u8) -> AppResult<()> {
    let encode_error =
        |err: image::ImageError| AppError::io("Could not save capture", io::Error::other(err));
    let create = || -> AppResult<io::BufWriter<fs::File>> {
        let file =
            fs::File::create(target).map_err(|err| AppError::io("Could not save capture", err))?;
        Ok(io::BufWriter::new(file))
    };

    match format {
        OutputFormat::Png => image
            .save_with_format(target, image::ImageFormat::Png)
            .map_err(encode_error),
        OutputFormat::Jpg => {
            let rgb = image.to_rgb8();
            let (width, height) = rgb.dimensions();
            JpegEncoder::new_with_quality(create()?, quality)
                .write_image(rgb.as_raw(), width, height, ExtendedColorType::Rgb8)
                .map_err(encode_error)
        }
        OutputFormat::Webp => {
            let rgba = image.to_rgba8();
            let (width, height) = rgba.dimensions();
            WebPEncoder::new_lossless(create()?)
                .write_image(rgba.as_raw(), width, height, ExtendedColorType::Rgba8)
                .map_err(encode_error)
        }
    }
}

fn unique_target(dir: &Path, pattern: &str, extension: &str, now: u64) -> AppResult<PathBuf> {
    for n in 1..=MAX_NAME_ATTEMPTS {
        let mut stem = render_pattern(pattern, now, n);
        if n > 1 && !pattern.contains("{n}") {
            stem.push_str(&format!("-{n}"));
        }
        let candidate = dir.join(format!("{stem}.{extension}"));
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(AppError::Conflict {
        message: "Could not find a free file name for this capture".to_owned(),
    })
}

fn render_pattern(pattern: &str, unix_seconds: u64, n: u32) -> String {
    let (year, month, day) = civil_from_days((unix_seconds / 86_400) as i64);
    let seconds_of_day = unix_seconds % 86_400;
    let date = format!("{year:04}-{month:02}-{day:02}");
    let time = format!(
        "{:02}-{:02}-{:02}",
        seconds_of_day / 3600,
        seconds_of_day % 3600 / 60,
        seconds_of_day % 60
    );
    pattern
        .replace("{date}", &date)
        .replace("{time}", &time)
        .replace("{n}", &n.to_string())
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * shifted_month + 2) / 5 + 1) as u32;
    let month = (if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    }) as u32;
    let year = year_of_era + era * 400;
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn file_uri_to_path(uri: &str) -> AppResult<PathBuf> {
    let encoded = uri
        .strip_prefix("file://")
        .ok_or_else(|| AppError::platform("Screenshot portal returned a non-file location"))?;
    Ok(PathBuf::from(percent_decode(encoded)?))
}

fn percent_decode(input: &str) -> AppResult<String> {
    let invalid = || AppError::platform("Screenshot location is malformed");
    let mut bytes = input.bytes();
    let mut out = Vec::with_capacity(input.len());
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let high = bytes.next().and_then(hex_value).ok_or_else(invalid)?;
            let low = bytes.next().and_then(hex_value).ok_or_else(invalid)?;
            out.push(high << 4 | low);
        } else {
            out.push(byte);
        }
    }
    String::from_utf8(out).map_err(|_| invalid())
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn extension_of(format: OutputFormat) -> &'static str {
    match format {
        OutputFormat::Png => "png",
        OutputFormat::Jpg => "jpg",
        OutputFormat::Webp => "webp",
    }
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_date_matches_known_days() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(11_017), (2000, 3, 1));
    }

    #[test]
    fn pattern_tokens_are_expanded() {
        // 2000-03-01 12:34:56 UTC
        let now = 11_017 * 86_400 + 12 * 3600 + 34 * 60 + 56;
        assert_eq!(
            render_pattern("shot-{date}-{time}-{n}", now, 3),
            "shot-2000-03-01-12-34-56-3"
        );
    }

    #[test]
    fn file_uri_is_decoded() {
        assert_eq!(
            file_uri_to_path("file:///tmp/a%20b.png").unwrap(),
            PathBuf::from("/tmp/a b.png")
        );
        assert!(file_uri_to_path("https://example.com/a.png").is_err());
        assert!(file_uri_to_path("file:///tmp/bad%2").is_err());
    }
}
