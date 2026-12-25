use crate::models::chgk_game::Game;
use crate::models::answer::Answer;

use chrono::{Datelike, Local};
use eframe::egui;
use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook};
use std::path::{Path, PathBuf};

// ============================================================
//                         Константы
// ============================================================

/// Город, записываемый в файлы экспорта.
const CITY: &str = "Магас";

/// Заголовок окна обзора. Должен совпадать с ViewportBuilder::with_title
/// в show_rosters_overview.
pub const OVERVIEW_WINDOW_TITLE: &str = "Все составы";

const RESULTS_FILENAME: &str = "excel_результаты.xlsx";
const ROSTERS_FILENAME: &str = "excel_составы.xlsx";
const TABLE_SHOT_FILENAME: &str = "результаты.png";
const OVERVIEW_SHOT_FILENAME: &str = "составы.png";

// ============================================================
//                  Excel-экспорт (одинаковый везде)
// ============================================================

pub fn export_to_excel(game: Option<Game>) {
    let Some(game) = &game else {
        eprintln!("Нет активной игры для экспорта");
        return;
    };

    let dir = match get_or_create_dir() {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Ошибка при создании папки: {}", e);
            return;
        }
    };

    export_results_to_excel(game, &dir);
    export_rosters_to_excel(game, &dir);
}

/// Числовой id команды: парсим строку, при неудаче — порядковый номер.
fn team_numeric_id(raw_id: &str, fallback: u32) -> u32 {
    raw_id.trim().parse().unwrap_or(fallback)
}

fn export_results_to_excel(game: &Game, dir: &Path) {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();

    worksheet.set_column_width(0, 10.0).unwrap(); // Team ID
    worksheet.set_column_width(1, 20.0).unwrap(); // Название
    worksheet.set_column_width(2, 15.0).unwrap(); // Город
    worksheet.set_column_width(3, 8.0).unwrap(); // Тур

    let fmt_ok = Format::new()
        .set_font_color(Color::RGB(0x008000))
        .set_align(FormatAlign::Center);

    let fmt_bad = Format::new()
        .set_font_color(Color::Red)
        .set_align(FormatAlign::Center);

    let fmt_question = Format::new()
        .set_font_color(Color::RGB(0x785000))
        .set_background_color(Color::Yellow)
        .set_align(FormatAlign::Center);

    let q_per_round = game.questions_per_round();
    let mut current_row = 1;

    for r_idx in 0..game.rounds.len() {
        worksheet.write(current_row, 0, "Team ID").unwrap();
        worksheet.write(current_row, 1, "Название").unwrap();
        worksheet.write(current_row, 2, "Город").unwrap();
        worksheet.write(current_row, 3, "Тур").unwrap();

        for q_offset in 0..q_per_round {
            let col = (4 + q_offset) as u16;
            worksheet.set_column_width(col, 4.0).unwrap();

            let global_q_num = (r_idx * q_per_round) + q_offset + 1;
            worksheet
                .write(current_row, col, global_q_num.to_string())
                .unwrap();
        }

        current_row += 1;

        for (t_idx, team) in game.teams.iter().enumerate() {
            worksheet
                .write(current_row, 0, team_numeric_id(&team.id, (t_idx + 1) as u32))
                .unwrap();
            worksheet.write(current_row, 1, &team.name).unwrap();
            worksheet.write(current_row, 2, CITY).unwrap();
            worksheet.write(current_row, 3, (r_idx + 1) as u32).unwrap();

            for q_idx in 0..q_per_round {
                let answer = game.answer(r_idx, q_idx, t_idx);
                let col = (4 + q_idx) as u16;

                let (text, fmt) = match answer {
                    Answer::Plus => ("1", &fmt_ok),
                    Answer::Minus => ("0", &fmt_bad),
                    Answer::Question => ("?", &fmt_question),
                    Answer::Empty => ("", &fmt_ok),
                };

                worksheet
                    .write_with_format(current_row, col, text, fmt)
                    .unwrap();
            }
            current_row += 1;
        }

        current_row += 1;
    }

    if let Err(e) = workbook.save(dir.join(RESULTS_FILENAME)) {
        eprintln!("Ошибка при сохранении Excel: {}", e);
    }
}

fn export_rosters_to_excel(game: &Game, dir: &Path) {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Составы").unwrap();

    sheet.set_column_width(0, 8.0).unwrap(); // Team ID
    sheet.set_column_width(1, 20.0).unwrap(); // Название
    sheet.set_column_width(2, 10.0).unwrap(); // Город
    sheet.set_column_width(3, 4.0).unwrap(); // К/Б/Л
    sheet.set_column_width(4, 8.0).unwrap(); // номер
    sheet.set_column_width(5, 20.0).unwrap(); // фамилия
    sheet.set_column_width(6, 15.0).unwrap(); // имя
    sheet.set_column_width(7, 22.0).unwrap(); // отчество

    // Выравнивание: короткие столбцы — по центру, ФИО — влево
    let al_center = Format::new().set_align(FormatAlign::Center);
    let al_left = Format::new().set_align(FormatAlign::Left);

    // Первый игрок команды отделяется линией сверху
    let border_center = Format::new()
        .set_align(FormatAlign::Center)
        .set_border_top(FormatBorder::Thin);
    let border_left = Format::new()
        .set_align(FormatAlign::Left)
        .set_border_top(FormatBorder::Thin);

    let mut row: u32 = 0;

    for team in &game.teams {
        for (p_idx, player) in team.roster.iter().enumerate() {
            let (f_center, f_left) = if p_idx == 0 {
                (&border_center, &border_left)
            } else {
                (&al_center, &al_left)
            };

            sheet
                .write_with_format(row, 0, team_numeric_id(&team.id, 0), f_center)
                .unwrap();
            sheet.write_with_format(row, 1, &team.name, f_left).unwrap();
            sheet.write_with_format(row, 2, CITY, f_center).unwrap();
            sheet.write_with_format(row, 3, &player.role, f_center).unwrap();
            sheet
                .write_with_format(row, 4, player.id.to_string(), f_center)
                .unwrap();
            sheet.write_with_format(row, 5, &player.last_name, f_left).unwrap();
            sheet.write_with_format(row, 6, &player.first_name, f_left).unwrap();
            sheet
                .write_with_format(row, 7, &player.middle_name, f_left)
                .unwrap();

            row += 1;
        }
    }

    if let Err(e) = workbook.save(dir.join(ROSTERS_FILENAME)) {
        eprintln!("Ошибка при сохранении составов: {}", e);
    }
}

pub fn get_or_create_dir() -> Result<PathBuf, std::io::Error> {
    let now = Local::now();
    let dir_name = format!("{:02}_{:02}", now.month(), now.day());
    let dir = PathBuf::from("data").join(dir_name);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

// ============================================================
//      Низкоуровневые X11-хелперы (xdotool / import)
// ============================================================

#[cfg(not(target_os = "windows"))]
mod x11 {
    use std::path::Path;

    /// Запускает xdotool и возвращает stdout (None при ошибке запуска).
    pub fn xdotool_output(args: &[&str]) -> Option<String> {
        let out = std::process::Command::new("xdotool")
            .args(args)
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        Some(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Запускает xdotool без вывода, возвращает успех.
    pub fn xdotool_run(args: &[&str]) -> bool {
        std::process::Command::new("xdotool")
            .args(args)
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }

    /// Заголовок X11-окна по id.
    pub fn window_title(win_id: &str) -> Option<String> {
        xdotool_output(&["getwindowname", win_id])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    }

    /// id всех X11-окон текущего процесса.
    pub fn own_window_ids(only_visible: bool) -> Vec<String> {
        let pid = std::process::id().to_string();
        let mut args = vec!["search"];
        if only_visible {
            args.push("--onlyvisible");
        }
        args.push("--pid");
        args.push(&pid);
        xdotool_output(&args)
            .map(|s| {
                s.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Снимает X11-окно целиком в файл (import из ImageMagick).
    pub fn capture_window(win_id: &str, out_path: &Path) -> Result<(), String> {
        let ok = std::process::Command::new("import")
            .args(["-window", win_id])
            .arg(out_path)
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            Ok(())
        } else {
            Err("import завершился с ошибкой".into())
        }
    }
}

// ============================================================
//      Windows-хелперы (PowerShell + System.Drawing + WinAPI)
// ============================================================

#[cfg(target_os = "windows")]
// ============================================================
//      Windows-хелперы (PowerShell + System.Drawing + WinAPI)
// ============================================================

#[cfg(target_os = "windows")]
mod win {
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    const B64: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    /// base64 от UTF-16LE — формат для powershell -EncodedCommand.
    pub fn b64_utf16le(s: &str) -> String {
        let bytes: Vec<u8> = s
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes().to_vec())
            .collect();
        let mut out = String::new();
        for chunk in bytes.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
            let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
            let n = (b0 << 16) | (b1 << 8) | b2;
            out.push(B64[(n >> 18) as usize & 63] as char);
            out.push(B64[(n >> 12) as usize & 63] as char);
            out.push(if chunk.len() > 1 {
                B64[(n >> 6) as usize & 63] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                B64[n as usize & 63] as char
            } else {
                '='
            });
        }
        out
    }

    pub fn powershell(script: &str) -> Result<String, String> {
        use std::os::windows::process::CommandExt;
        let out = Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-EncodedCommand",
                &b64_utf16le(script),
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("не удалось запустить powershell: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "powershell код {:?}; stderr: {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    fn esc(s: &str) -> String {
        s.replace('\'', "''")
    }

    const PS_PRELUDE: &str = r#"
Add-Type -AssemblyName System.Drawing
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
using System.Text;
using System.Drawing;
using System.Drawing.Imaging;
using System.Collections.Generic;

public class W {
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lp);
    public delegate bool EnumProc(IntPtr h, IntPtr lp);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder sb, int max);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    public struct RECT { public int L, T, R, B; }
    public struct POINT { public int X, Y; }

    public static List<long> Find(uint pid, string sub, bool exclude) {
        var res = new List<long>();
        EnumWindows((h, lp) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p == pid && IsWindowVisible(h)) {
                var sb = new StringBuilder(512);
                GetWindowText(h, sb, 512);
                string t = sb.ToString();
                bool ok = exclude ? !t.Contains(sub) : t.Contains(sub);
                if (ok) res.Add(h.ToInt64());
            }
            return true;
        }, IntPtr.Zero);
        return res;
    }

    static bool MostlyBlack(Bitmap bmp) {
        int nonBlack = 0;
        for (int y = 0; y < bmp.Height; y += 16)
            for (int x = 0; x < bmp.Width; x += 16) {
                var c = bmp.GetPixel(x, y);
                if (c.R + c.G + c.B > 24) nonBlack++;
            }
        return nonBlack == 0;
    }

    // cw <= 0 — вся клиентская область; иначе прямоугольник от её угла
    public static string Shot(IntPtr h, int cx, int cy, int cw, int ch, string path) {
        RECT wr; GetWindowRect(h, out wr);
        int ww = wr.R - wr.L, wh = wr.B - wr.T;
        if (ww <= 0 || wh <= 0) return "no-window";

        POINT pt; pt.X = 0; pt.Y = 0;
        ClientToScreen(h, ref pt);
        int offX = pt.X - wr.L;
        int offY = pt.Y - wr.T;

        RECT cr; GetClientRect(h, out cr);
        int clientW = cr.R - cr.L, clientH = cr.B - cr.T;

        Bitmap bmp = null;
        try {
            bmp = new Bitmap(ww, wh);
            using (var g = Graphics.FromImage(bmp)) {
                IntPtr hdc = g.GetHdc();
                PrintWindow(h, hdc, 2); // PW_RENDERFULLCONTENT
                g.ReleaseHdc(hdc);
            }
            if (MostlyBlack(bmp)) { bmp.Dispose(); bmp = null; }
        } catch { bmp = null; }

        if (bmp == null) {
            ShowWindow(h, 5);
            SetForegroundWindow(h);
            System.Threading.Thread.Sleep(300);
            bmp = new Bitmap(ww, wh);
            using (var g = Graphics.FromImage(bmp)) {
                g.CopyFromScreen(wr.L, wr.T, 0, 0, new Size(ww, wh));
            }
        }

        int sx, sy, sw, sh;
        if (cw <= 0) { sx = offX; sy = offY; sw = clientW; sh = clientH; }
        else { sx = offX + cx; sy = offY + cy; sw = cw; sh = ch; }

        sx = Math.Max(0, Math.Min(sx, ww - 1));
        sy = Math.Max(0, Math.Min(sy, wh - 1));
        sw = Math.Min(sw, ww - sx);
        sh = Math.Min(sh, wh - sy);
        if (sw <= 0 || sh <= 0) return "bad-rect";

        using (var res = bmp.Clone(new Rectangle(sx, sy, sw, sh), bmp.PixelFormat)) {
            res.Save(path, ImageFormat.Png);
        }
        bmp.Dispose();
        return "ok";
    }
}
'@
[W]::SetProcessDPIAware() | Out-Null
"#;

    pub fn run_mode(
        mode: &str,
        title: &str,
        handle: &str,
        path: &str,
        x: i32,
        y: i32,
        w: u32,
        h: u32,
    ) -> Result<String, String> {
        let script = format!(
            r#"{prelude}
$mode = '{mode}'
$title = '{title}'
$path = '{path}'
$procId = [uint32]{pid}
$handle = [IntPtr]{handle}
$x = {x}; $y = {y}; $w = {w}; $hh = {h}
if ($mode -eq 'find') {{
    [W]::Find($procId, $title, $false) | ForEach-Object {{ $_ }}
}}
elseif ($mode -eq 'findmain') {{
    $found = [W]::Find($procId, $title, $true)
    if ($found.Count -gt 0) {{ $found[0] }} else {{ '-1' }}
}}
elseif ($mode -eq 'shot') {{
    [W]::Shot($handle, 0, 0, 0, 0, $path)
}}
elseif ($mode -eq 'shotrect') {{
    [W]::Shot($handle, $x, $y, [int]$w, [int]$hh, $path)
}}
elseif ($mode -eq 'hide') {{
    [W]::ShowWindow($handle, 0) | Out-Null
    'ok'
}}
elseif ($mode -eq 'show') {{
    [W]::ShowWindow($handle, 5) | Out-Null
    [W]::SetForegroundWindow($handle) | Out-Null
    'ok'
}}
"#,
            prelude = PS_PRELUDE,
            mode = esc(mode),
            title = esc(title),
            path = esc(path),
            pid = std::process::id(),
            handle = if handle.is_empty() { "0" } else { handle },
            x = x,
            y = y,
            w = w,
            h = h,
        );
        powershell(&script)
    }
}

// ============================================================
//                 Скриншоты: публичный API (X11)
// ============================================================

#[cfg(not(target_os = "windows"))]
pub fn find_window_by_title(title: &str) -> Option<String> {
    use x11::*;

    // быстрый путь: поиск по имени
    if let Some(id) = xdotool_output(&["search", "--name", title]).and_then(|s| {
        s.lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .map(String::from)
    }) {
        return Some(id);
    }

    // запасной путь: окна процесса, имя сверяем в Rust (кириллица и локали)
    own_window_ids(false).into_iter().find(|id| {
        window_title(id)
            .is_some_and(|name| name.contains(title))
    })
}

#[cfg(not(target_os = "windows"))]
pub fn screenshot_window_by_title(title: &str) -> Result<(), Box<dyn std::error::Error>> {
    use x11::capture_window;

    let dir = get_or_create_dir()?;
    let path = dir.join(OVERVIEW_SHOT_FILENAME);

    let Some(win_id) = find_window_by_title(title) else {
        return Err(format!("окно \"{title}\" не найдено").into());
    };
    eprintln!("DBG: снимок окна {title}, id={win_id}");
    capture_window(&win_id, &path).map_err(Into::into)
}

#[cfg(not(target_os = "windows"))]
pub fn save_region_screenshot(
    rect: egui::Rect,
    ctx: &egui::Context,
) -> Result<(), Box<dyn std::error::Error>> {
    use x11::{own_window_ids, window_title};

    let ppp = ctx.pixels_per_point();

    // Главное окно = видимое окно процесса, не являющееся окном обзора
    let win_id = own_window_ids(true)
        .into_iter()
        .find(|id| window_title(id).map_or(true, |n| !n.contains(OVERVIEW_WINDOW_TITLE)))
        .ok_or("главное окно не найдено на X-сервере")?;

    // Область внутри окна: egui-координаты отсчитываются от клиентской области
    let x = (rect.min.x * ppp) as i32;
    let y = (rect.min.y * ppp) as i32;
    let w = (rect.width() * ppp).max(1.0) as u32;
    let h = (rect.height() * ppp).max(1.0) as u32;

    eprintln!("DBG: win_id={win_id} crop {w}x{h}+{x}+{y}");

    let dir = get_or_create_dir()?;
    let path = dir.join(TABLE_SHOT_FILENAME);

    let st = std::process::Command::new("import")
        .args([
            "-window",
            &win_id,
            "-crop",
            &format!("{w}x{h}+{x}+{y}"),
        ])
        .arg(path.to_string_lossy().to_string())
        .status()?;
    if !st.success() {
        return Err("import завершился с ошибкой".into());
    }
    Ok(())
}

#[cfg(not(target_os = "windows"))]
pub fn with_window_hidden<F: FnMut()>(
    title: &str,
    mut action: F,
) -> Result<(), Box<dyn std::error::Error>> {
    use x11::xdotool_run;

    match find_window_by_title(title) {
        None => {
            action(); // окна нет — прятать нечего
            Ok(())
        }
        Some(id) => {
            xdotool_run(&["windowunmap", "--sync", &id]);
            action();
            xdotool_run(&["windowmap", "--sync", &id]);
            Ok(())
        }
    }
}

// ============================================================
//                 Скриншоты: публичный API (Windows)
// ============================================================

#[cfg(target_os = "windows")]
pub fn find_window_by_title(title: &str) -> Option<String> {
    let out = win::run_mode("find", title, "", "", 0, 0, 0, 0).ok()?;
    out.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && l.parse::<i64>().is_ok())
        .map(String::from)
}

#[cfg(target_os = "windows")]
pub fn screenshot_window_by_title(title: &str) -> Result<(), Box<dyn std::error::Error>> {
    let handle =
        find_window_by_title(title).ok_or_else(|| format!("окно \"{title}\" не найдено"))?;

    let dir = get_or_create_dir()?;
    let path = dir.join(OVERVIEW_SHOT_FILENAME);

    let res = win::run_mode(
        "shot",
        title,
        &handle,
        &path.to_string_lossy(),
        0,
        0,
        0,
        0,
    )?;
    if res.trim() == "ok" {
        Ok(())
    } else {
        Err("снимок не удался".into())
    }
}

#[cfg(target_os = "windows")]
pub fn save_region_screenshot(
    rect: egui::Rect,
    ctx: &egui::Context,
) -> Result<(), Box<dyn std::error::Error>> {
    let ppp = ctx.pixels_per_point();

    // Главное окно = видимое окно процесса, чей заголовок НЕ содержит окно обзора
    let out = win::run_mode("findmain", OVERVIEW_WINDOW_TITLE, "", "", 0, 0, 0, 0)?;
    let handle = out.trim().to_string();
    if handle.is_empty() || handle == "-1" {
        return Err("главное окно не найдено".into());
    }

    let x = (rect.min.x * ppp) as i32;
    let y = (rect.min.y * ppp) as i32;
    let w = (rect.width() * ppp).max(1.0) as u32;
    let h = (rect.height() * ppp).max(1.0) as u32;

    let dir = get_or_create_dir()?;
    let path = dir.join(TABLE_SHOT_FILENAME);

    let res = win::run_mode(
        "shotrect",
        OVERVIEW_WINDOW_TITLE,
        &handle,
        &path.to_string_lossy(),
        x,
        y,
        w,
        h,
    )?;
    if res.trim() == "ok" {
        Ok(())
    } else {
        Err("снимок не удался".into())
    }
}

#[cfg(target_os = "windows")]
pub fn with_window_hidden<F: FnMut()>(
    title: &str,
    mut action: F,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(handle) = find_window_by_title(title) else {
        action(); // окна нет — прятать нечего
        return Ok(());
    };
    let _ = win::run_mode("hide", title, &handle, "", 0, 0, 0, 0);
    action();
    let _ = win::run_mode("show", title, &handle, "", 0, 0, 0, 0);
    Ok(())
}
