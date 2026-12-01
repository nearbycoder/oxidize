use std::collections::HashMap;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock, RwLock};

use ab_glyph::{Font, FontRef, GlyphId, PxScale, ScaleFont, point};
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::imageops::FilterType;
use image::{ImageEncoder, Rgba, RgbaImage};

use crate::models::VerifiedKind;
use crate::support::hot_cache;

pub const OG_WIDTH: u32 = 1200;
pub const OG_HEIGHT: u32 = 630;

const FONT_REGULAR_BYTES: &[u8] = include_bytes!("../assets/OpenSans-Regular.ttf");
const FONT_BOLD_BYTES: &[u8] = include_bytes!("../assets/OpenSans-Bold.ttf");
const FONT_EXTRABOLD_BYTES: &[u8] = include_bytes!("../assets/OpenSans-ExtraBold.ttf");
const LOGO_PNG_BYTES: &[u8] = include_bytes!("../assets/logo-96.png");

#[derive(Clone, Copy)]
enum FontWeight {
    Regular,
    Bold,
    ExtraBold,
}

fn font_regular() -> &'static FontRef<'static> {
    static FONT: OnceLock<FontRef<'static>> = OnceLock::new();
    FONT.get_or_init(|| FontRef::try_from_slice(FONT_REGULAR_BYTES).expect("bundled OpenSans-Regular.ttf"))
}

fn font_bold() -> &'static FontRef<'static> {
    static FONT: OnceLock<FontRef<'static>> = OnceLock::new();
    FONT.get_or_init(|| FontRef::try_from_slice(FONT_BOLD_BYTES).expect("bundled OpenSans-Bold.ttf"))
}

fn font_extrabold() -> &'static FontRef<'static> {
    static FONT: OnceLock<FontRef<'static>> = OnceLock::new();
    FONT.get_or_init(|| FontRef::try_from_slice(FONT_EXTRABOLD_BYTES).expect("bundled OpenSans-ExtraBold.ttf"))
}

fn font_for(weight: FontWeight) -> &'static FontRef<'static> {
    match weight {
        FontWeight::Regular => font_regular(),
        FontWeight::Bold => font_bold(),
        FontWeight::ExtraBold => font_extrabold(),
    }
}

fn brand_logo() -> &'static RgbaImage {
    static LOGO: OnceLock<RgbaImage> = OnceLock::new();
    LOGO.get_or_init(|| {
        image::load_from_memory(LOGO_PNG_BYTES)
            .expect("bundled logo-96.png")
            .to_rgba8()
    })
}

pub struct PostOgData<'a> {
    pub post_id: i64,
    pub body: &'a str,
    pub author_name: &'a str,
    pub author_handle: &'a str,
    pub author_verified: VerifiedKind,
    pub author_avatar_url: Option<&'a str>,
    pub date_label: &'a str,
    pub media_url: Option<&'a str>,
    pub is_sensitive: bool,
    pub quoted_author_handle: Option<&'a str>,
    pub quoted_body: Option<&'a str>,
    pub poll_options: Vec<(String, u8)>,
    pub likes_count: i64,
    pub reposts_count: i64,
    pub replies_count: i64,
    pub views_count: i64,
    pub app_host: &'a str,
}

pub struct ProfileOgData<'a> {
    pub name: &'a str,
    pub handle: &'a str,
    pub verified: VerifiedKind,
    pub bio: &'a str,
    pub avatar_url: Option<&'a str>,
    pub banner_url: Option<&'a str>,
    pub followers_count: i64,
    pub following_count: i64,
    pub posts_count: i64,
    pub app_host: &'a str,
}

pub struct ListOgData<'a> {
    pub name: &'a str,
    pub owner_handle: &'a str,
    pub description: &'a str,
    pub members_count: i64,
    pub app_host: &'a str,
}

type OgPngCache = RwLock<(u64, HashMap<String, Arc<Vec<u8>>>)>;

#[derive(Clone, Copy)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[derive(Clone, Copy)]
struct TextBlock {
    x: f32,
    y: f32,
    max_width: f32,
    px: f32,
    line_height: f32,
    max_lines: usize,
    weight: FontWeight,
    color: [u8; 3],
}

pub fn cached_png<F>(key: &str, epoch_bound: bool, render: F) -> Arc<Vec<u8>>
where
    F: FnOnce() -> RgbaImage,
{
    static CACHE: OnceLock<OgPngCache> = OnceLock::new();
    let cache = CACHE.get_or_init(|| RwLock::new((0, HashMap::with_capacity(64))));
    let current_epoch = if epoch_bound { hot_cache::feed_epoch() } else { 0 };

    if let Ok(guard) = cache.read()
        && (!epoch_bound || guard.0 == current_epoch)
        && let Some(hit) = guard.1.get(key)
    {
        return Arc::clone(hit);
    }

    let img = render();
    let bytes = Arc::new(encode_png(&img));

    if let Ok(mut guard) = cache.write() {
        if epoch_bound && guard.0 != current_epoch {
            guard.1.clear();
            guard.0 = current_epoch;
        }
        if guard.1.len() >= 256 {
            guard.1.clear();
        }
        guard.1.insert(key.to_owned(), Arc::clone(&bytes));
    }

    bytes
}

fn encode_png(img: &RgbaImage) -> Vec<u8> {
    let mut buf = Vec::with_capacity(128 * 1024);
    let encoder = PngEncoder::new_with_quality(Cursor::new(&mut buf), CompressionType::Fast, PngFilter::Sub);
    let _ = encoder.write_image(img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgba8);
    buf
}

pub fn app_host() -> String {
    let config = laravel::config();
    let raw = config.app.url.trim();
    let stripped = raw
        .strip_prefix("https://")
        .or_else(|| raw.strip_prefix("http://"))
        .unwrap_or(raw);
    stripped.trim_end_matches('/').to_owned()
}

pub fn render_default_card(host: &str) -> RgbaImage {
    let mut img = create_backdrop();
    draw_card_frame(&mut img);

    // Top accent logo + wordmark
    let logo = brand_logo();
    blit_rgba(&mut img, logo, 92, 108, 92, 92);
    draw_text(
        &mut img,
        "Oxidize",
        206.0,
        180.0,
        68.0,
        FontWeight::ExtraBold,
        [248, 249, 250],
    );

    // Headline + subtitle
    draw_text(
        &mut img,
        "Microblogging at native Rust speed.",
        94.0,
        286.0,
        42.0,
        FontWeight::Bold,
        [244, 245, 247],
    );
    draw_rich_wrapped_text(
        &mut img,
        "Full-stack microblogging powered by #LaravelRust, Inertia v3, Reverb live updates, Durable Workflows, and a 28-tool #MCP server.",
        TextBlock {
            x: 94.0,
            y: 344.0,
            max_width: 980.0,
            px: 28.0,
            line_height: 40.0,
            max_lines: 3,
            weight: FontWeight::Regular,
            color: [156, 163, 175],
        },
    );

    // Feature pills
    let pills = [
        "Laravel for Rust",
        "Inertia v3 + React",
        "Reverb WebSockets",
        "28-Tool MCP",
    ];
    let mut px = 94;
    for (idx, label) in pills.iter().enumerate() {
        let tw = measure_text(label, 20.0, FontWeight::Bold);
        let pw = (tw.ceil() as i32) + 34;
        let bg = if idx == 0 { [245, 48, 3, 42] } else { [29, 155, 240, 28] };
        let border = if idx == 0 { [245, 48, 3, 140] } else { [47, 51, 54, 220] };
        let fg = if idx == 0 { [255, 138, 92] } else { [212, 218, 224] };
        let pill_rect = Rect {
            x: px,
            y: 456,
            w: pw,
            h: 42,
        };
        fill_rounded_rect(&mut img, pill_rect.x, pill_rect.y, pill_rect.w, pill_rect.h, 21.0, bg);
        stroke_rounded_rect(&mut img, pill_rect, 21.0, 1.5, border);
        draw_text(&mut img, label, (px + 17) as f32, 484.0, 20.0, FontWeight::Bold, fg);
        px += pw + 14;
    }

    // Bottom bar
    fill_rect(&mut img, 84, 524, 1032, 1, [47, 51, 54, 180]);
    draw_text(&mut img, host, 94.0, 566.0, 22.0, FontWeight::Bold, [245, 48, 3]);
    draw_text(
        &mut img,
        "Posts  ·  Threads  ·  Polls  ·  DMs  ·  MCP",
        686.0,
        566.0,
        20.0,
        FontWeight::Regular,
        [139, 148, 158],
    );

    img
}

pub fn render_post_card(data: &PostOgData<'_>) -> RgbaImage {
    let mut img = create_backdrop();
    draw_card_frame(&mut img);

    // Header: avatar + author identity + top-right brand stamp
    let avatar_img = data.author_avatar_url.and_then(load_local_image);
    draw_avatar(
        &mut img,
        88,
        84,
        74,
        data.author_name,
        data.author_handle,
        avatar_img.as_ref(),
    );

    let name_x = 180.0;
    let display_name = truncate_chars(data.author_name, 28);
    draw_text(
        &mut img,
        &display_name,
        name_x,
        118.0,
        32.0,
        FontWeight::ExtraBold,
        [248, 249, 250],
    );
    let name_w = measure_text(&display_name, 32.0, FontWeight::ExtraBold);
    if data.author_verified != VerifiedKind::None {
        draw_verified_badge(&mut img, (name_x + name_w + 18.0) as i32, 107, data.author_verified);
    }

    let handle_line = if data.date_label.is_empty() {
        format!("@{}", data.author_handle)
    } else {
        format!("@{}  ·  {}", data.author_handle, data.date_label)
    };
    draw_text(
        &mut img,
        &handle_line,
        name_x,
        151.0,
        22.0,
        FontWeight::Regular,
        [139, 148, 158],
    );

    draw_brand_corner(&mut img, data.app_host);

    // Media preview (when present and not sensitive)
    let media_img = if !data.is_sensitive {
        data.media_url.and_then(load_local_image)
    } else {
        None
    };

    let body_text = data.body.trim();
    if let Some(photo) = media_img.as_ref() {
        // Two-column layout: text on left, rounded media thumbnail on right
        let text_to_draw = if body_text.is_empty() {
            "Shared media on Oxidize"
        } else {
            body_text
        };
        draw_rich_wrapped_text(
            &mut img,
            text_to_draw,
            TextBlock {
                x: 88.0,
                y: 218.0,
                max_width: 615.0,
                px: 31.0,
                line_height: 44.0,
                max_lines: 6,
                weight: FontWeight::Regular,
                color: [242, 244, 247],
            },
        );

        let mx = 740;
        let my = 184;
        let mw = 370;
        let mh = 310;
        fill_rounded_rect(&mut img, mx - 2, my - 2, mw + 4, mh + 4, 22.0, [47, 51, 54, 210]);
        blit_image_rounded(&mut img, photo, mx, my, mw, mh, 20.0);
    } else {
        // Full-width prose layout
        let has_extra = !data.poll_options.is_empty() || data.quoted_body.is_some() || data.is_sensitive;
        let (font_size, line_height, max_lines) = if !has_extra && body_text.chars().count() <= 115 {
            (42.0, 56.0, 4)
        } else if has_extra {
            (32.0, 44.0, 3)
        } else {
            (35.0, 48.0, 6)
        };

        let text_to_draw = if body_text.is_empty() {
            "Shared a post on Oxidize"
        } else {
            body_text
        };
        let end_y = draw_rich_wrapped_text(
            &mut img,
            text_to_draw,
            TextBlock {
                x: 88.0,
                y: 224.0,
                max_width: 1020.0,
                px: font_size,
                line_height,
                max_lines,
                weight: FontWeight::Regular,
                color: [242, 244, 247],
            },
        );

        if data.is_sensitive && data.media_url.is_some() {
            let py = (end_y + 18.0).min(440.0) as i32;
            let badge_rect = Rect {
                x: 88,
                y: py,
                w: 370,
                h: 44,
            };
            fill_rounded_rect(
                &mut img,
                badge_rect.x,
                badge_rect.y,
                badge_rect.w,
                badge_rect.h,
                22.0,
                [245, 158, 11, 34],
            );
            stroke_rounded_rect(&mut img, badge_rect, 22.0, 1.5, [245, 158, 11, 130]);
            draw_text(
                &mut img,
                "Sensitive media · View on Oxidize",
                110.0,
                (py + 29) as f32,
                20.0,
                FontWeight::Bold,
                [251, 191, 36],
            );
        } else if !data.poll_options.is_empty() {
            let mut py = (end_y + 18.0).max(310.0) as i32;
            for (label, pct) in data.poll_options.iter().take(3) {
                if py + 44 > 504 {
                    break;
                }
                let bar_w = 1020;
                let bar_rect = Rect {
                    x: 88,
                    y: py,
                    w: bar_w,
                    h: 42,
                };
                fill_rounded_rect(
                    &mut img,
                    bar_rect.x,
                    bar_rect.y,
                    bar_rect.w,
                    bar_rect.h,
                    12.0,
                    [24, 27, 34, 255],
                );
                let fill_w = ((bar_w as f32) * ((*pct as f32).clamp(4.0, 100.0) / 100.0)) as i32;
                fill_rounded_rect(&mut img, 88, py, fill_w.max(24), 42, 12.0, [29, 155, 240, 58]);
                stroke_rounded_rect(&mut img, bar_rect, 12.0, 1.2, [47, 51, 54, 200]);

                let opt_label = truncate_chars(label, 54);
                draw_text(
                    &mut img,
                    &opt_label,
                    106.0,
                    (py + 28) as f32,
                    21.0,
                    FontWeight::Bold,
                    [240, 242, 245],
                );
                let pct_str = format!("{pct}%");
                let pw = measure_text(&pct_str, 21.0, FontWeight::Bold);
                draw_text(
                    &mut img,
                    &pct_str,
                    (88 + bar_w - 18) as f32 - pw,
                    (py + 28) as f32,
                    21.0,
                    FontWeight::Bold,
                    [125, 211, 252],
                );
                py += 52;
            }
        } else if let Some(qbody) = data.quoted_body {
            let qy = (end_y + 18.0).clamp(320.0, 384.0) as i32;
            let qh = (506 - qy).clamp(96, 130);
            let quote_rect = Rect {
                x: 88,
                y: qy,
                w: 1020,
                h: qh,
            };
            fill_rounded_rect(
                &mut img,
                quote_rect.x,
                quote_rect.y,
                quote_rect.w,
                quote_rect.h,
                18.0,
                [22, 24, 30, 255],
            );
            stroke_rounded_rect(&mut img, quote_rect, 18.0, 1.5, [47, 51, 54, 220]);
            if let Some(qhandle) = data.quoted_author_handle {
                draw_text(
                    &mut img,
                    &format!("Quoted @{qhandle}"),
                    112.0,
                    (qy + 34) as f32,
                    20.0,
                    FontWeight::Bold,
                    [29, 155, 240],
                );
            }
            draw_rich_wrapped_text(
                &mut img,
                qbody,
                TextBlock {
                    x: 112.0,
                    y: (qy + 66) as f32,
                    max_width: 972.0,
                    px: 22.0,
                    line_height: 30.0,
                    max_lines: 2,
                    weight: FontWeight::Regular,
                    color: [203, 213, 225],
                },
            );
        }
    }

    // Footer divider & engagement metrics
    fill_rect(&mut img, 84, 518, 1032, 1, [47, 51, 54, 180]);
    let stats = [
        (format_compact(data.replies_count), "Replies", [29, 155, 240]),
        (format_compact(data.reposts_count), "Reposts", [16, 185, 129]),
        (format_compact(data.likes_count), "Likes", [244, 63, 94]),
        (format_compact(data.views_count), "Views", [156, 163, 175]),
    ];
    let mut sx = 88.0;
    for (num, label, accent) in stats {
        draw_text(&mut img, &num, sx, 560.0, 24.0, FontWeight::ExtraBold, [244, 245, 247]);
        sx += measure_text(&num, 24.0, FontWeight::ExtraBold) + 8.0;
        draw_text(&mut img, label, sx, 560.0, 21.0, FontWeight::Regular, accent);
        sx += measure_text(label, 21.0, FontWeight::Regular) + 34.0;
    }

    let url_label = format!("{}/posts/{}", data.app_host, data.post_id);
    let url_w = measure_text(&url_label, 20.0, FontWeight::Bold);
    draw_text(
        &mut img,
        &url_label,
        1112.0 - url_w,
        560.0,
        20.0,
        FontWeight::Bold,
        [139, 148, 158],
    );

    img
}

pub fn render_profile_card(data: &ProfileOgData<'_>) -> RgbaImage {
    let mut img = create_backdrop();
    draw_card_frame(&mut img);

    // Banner strip at top of card
    let bx = 46;
    let by = 46;
    let bw = 1108;
    let bh = 166;
    if let Some(banner) = data.banner_url.and_then(load_local_image) {
        blit_image_rounded(&mut img, &banner, bx, by, bw, bh, 22.0);
        // Subtle dark scrim for crisp contrast
        fill_rounded_rect(&mut img, bx, by, bw, bh, 22.0, [9, 10, 14, 110]);
    } else {
        draw_banner_gradient(&mut img, bx, by, bw, bh);
    }

    // Brand badge on banner top-right
    let logo = brand_logo();
    blit_rgba(&mut img, logo, 962, 68, 40, 40);
    draw_text(
        &mut img,
        "Oxidize",
        1012.0,
        96.0,
        24.0,
        FontWeight::ExtraBold,
        [248, 249, 250],
    );

    // Overlapping avatar circle
    fill_rounded_rect(&mut img, 80, 134, 136, 136, 68.0, [17, 19, 24, 255]);
    let avatar_img = data.avatar_url.and_then(load_local_image);
    draw_avatar(&mut img, 88, 142, 120, data.name, data.handle, avatar_img.as_ref());

    // Name + verified + handle
    let display_name = truncate_chars(data.name, 28);
    draw_text(
        &mut img,
        &display_name,
        88.0,
        326.0,
        44.0,
        FontWeight::ExtraBold,
        [248, 249, 250],
    );
    let name_w = measure_text(&display_name, 44.0, FontWeight::ExtraBold);
    if data.verified != VerifiedKind::None {
        draw_verified_badge(&mut img, (88.0 + name_w + 22.0) as i32, 311, data.verified);
    }
    draw_text(
        &mut img,
        &format!("@{}", data.handle),
        88.0,
        366.0,
        26.0,
        FontWeight::Regular,
        [139, 148, 158],
    );

    let bio = if data.bio.trim().is_empty() {
        "Building and sharing live on Oxidize."
    } else {
        data.bio.trim()
    };
    draw_rich_wrapped_text(
        &mut img,
        bio,
        TextBlock {
            x: 88.0,
            y: 420.0,
            max_width: 1020.0,
            px: 27.0,
            line_height: 38.0,
            max_lines: 2,
            weight: FontWeight::Regular,
            color: [218, 224, 232],
        },
    );

    // Footer stats
    fill_rect(&mut img, 84, 514, 1032, 1, [47, 51, 54, 180]);
    let stats = [
        (format_compact(data.following_count), "Following"),
        (format_compact(data.followers_count), "Followers"),
        (format_compact(data.posts_count), "Posts"),
    ];
    let mut sx = 88.0;
    for (num, label) in stats {
        draw_text(&mut img, &num, sx, 560.0, 26.0, FontWeight::ExtraBold, [248, 249, 250]);
        sx += measure_text(&num, 26.0, FontWeight::ExtraBold) + 8.0;
        draw_text(&mut img, label, sx, 560.0, 22.0, FontWeight::Regular, [139, 148, 158]);
        sx += measure_text(label, 22.0, FontWeight::Regular) + 38.0;
    }

    let url_label = format!("{}/@{}", data.app_host, data.handle);
    let url_w = measure_text(&url_label, 20.0, FontWeight::Bold);
    draw_text(
        &mut img,
        &url_label,
        1112.0 - url_w,
        560.0,
        20.0,
        FontWeight::Bold,
        [245, 48, 3],
    );

    img
}

pub fn render_hashtag_card(tag: &str, posts_count: i64, host: &str) -> RgbaImage {
    let mut img = create_backdrop();
    draw_card_frame(&mut img);
    draw_brand_corner(&mut img, host);

    let tag_badge = Rect {
        x: 92,
        y: 132,
        w: 248,
        h: 40,
    };
    fill_rounded_rect(
        &mut img,
        tag_badge.x,
        tag_badge.y,
        tag_badge.w,
        tag_badge.h,
        20.0,
        [245, 48, 3, 40],
    );
    stroke_rounded_rect(&mut img, tag_badge, 20.0, 1.5, [245, 48, 3, 140]);
    draw_text(
        &mut img,
        "TRENDING HASHTAG",
        114.0,
        159.0,
        18.0,
        FontWeight::ExtraBold,
        [255, 138, 92],
    );

    let title = format!("#{}", truncate_chars(tag, 26));
    draw_text(
        &mut img,
        &title,
        92.0,
        278.0,
        68.0,
        FontWeight::ExtraBold,
        [29, 155, 240],
    );

    let subtitle = if posts_count > 0 {
        format!(
            "{} {} discussing #{} right now on Oxidize.",
            format_compact(posts_count),
            if posts_count == 1 { "post" } else { "posts" },
            tag
        )
    } else {
        format!("Explore the latest posts tagged #{tag} on Oxidize.")
    };
    draw_rich_wrapped_text(
        &mut img,
        &subtitle,
        TextBlock {
            x: 92.0,
            y: 352.0,
            max_width: 980.0,
            px: 30.0,
            line_height: 42.0,
            max_lines: 2,
            weight: FontWeight::Regular,
            color: [203, 213, 225],
        },
    );

    fill_rect(&mut img, 84, 514, 1032, 1, [47, 51, 54, 180]);
    draw_text(
        &mut img,
        &format!("{host}/hashtag/{tag}"),
        92.0,
        560.0,
        22.0,
        FontWeight::Bold,
        [139, 148, 158],
    );

    img
}

pub fn render_list_card(data: &ListOgData<'_>) -> RgbaImage {
    let mut img = create_backdrop();
    draw_card_frame(&mut img);
    draw_brand_corner(&mut img, data.app_host);

    let list_badge = Rect {
        x: 92,
        y: 126,
        w: 202,
        h: 40,
    };
    fill_rounded_rect(
        &mut img,
        list_badge.x,
        list_badge.y,
        list_badge.w,
        list_badge.h,
        20.0,
        [29, 155, 240, 38],
    );
    stroke_rounded_rect(&mut img, list_badge, 20.0, 1.5, [29, 155, 240, 140]);
    draw_text(
        &mut img,
        "CURATED LIST",
        116.0,
        153.0,
        18.0,
        FontWeight::ExtraBold,
        [125, 211, 252],
    );

    let title = truncate_chars(data.name, 30);
    draw_text(
        &mut img,
        &title,
        92.0,
        258.0,
        56.0,
        FontWeight::ExtraBold,
        [248, 249, 250],
    );

    draw_text(
        &mut img,
        &format!(
            "Curated by @{}  ·  {} {}",
            data.owner_handle,
            format_compact(data.members_count),
            if data.members_count == 1 { "member" } else { "members" }
        ),
        92.0,
        308.0,
        25.0,
        FontWeight::Bold,
        [245, 48, 3],
    );

    let desc = if data.description.trim().is_empty() {
        "Follow a focused timeline of hand-picked accounts on Oxidize."
    } else {
        data.description.trim()
    };
    draw_rich_wrapped_text(
        &mut img,
        desc,
        TextBlock {
            x: 92.0,
            y: 374.0,
            max_width: 990.0,
            px: 28.0,
            line_height: 40.0,
            max_lines: 3,
            weight: FontWeight::Regular,
            color: [203, 213, 225],
        },
    );

    fill_rect(&mut img, 84, 514, 1032, 1, [47, 51, 54, 180]);
    draw_text(
        &mut img,
        data.app_host,
        92.0,
        560.0,
        22.0,
        FontWeight::Bold,
        [139, 148, 158],
    );

    img
}

fn draw_brand_corner(img: &mut RgbaImage, host: &str) {
    let logo = brand_logo();
    blit_rgba(img, logo, 932, 88, 44, 44);
    draw_text(
        img,
        "Oxidize",
        988.0,
        114.0,
        26.0,
        FontWeight::ExtraBold,
        [248, 249, 250],
    );
    draw_text(
        img,
        &truncate_chars(host, 20),
        988.0,
        136.0,
        15.0,
        FontWeight::Regular,
        [139, 148, 158],
    );
}

fn create_backdrop() -> RgbaImage {
    let mut img = RgbaImage::new(OG_WIDTH, OG_HEIGHT);
    let w = OG_WIDTH as f32;
    let h = OG_HEIGHT as f32;

    for y in 0..OG_HEIGHT {
        let yf = y as f32;
        for x in 0..OG_WIDTH {
            let xf = x as f32;

            let dx1 = (xf - 180.0) / 620.0;
            let dy1 = (yf - 80.0) / 460.0;
            let glow1 = (1.0 - (dx1 * dx1 + dy1 * dy1).sqrt()).clamp(0.0, 1.0);
            let glow1 = glow1 * glow1 * 0.24;

            let dx2 = (xf - (w - 140.0)) / 580.0;
            let dy2 = (yf - (h - 70.0)) / 420.0;
            let glow2 = (1.0 - (dx2 * dx2 + dy2 * dy2).sqrt()).clamp(0.0, 1.0);
            let glow2 = glow2 * glow2 * 0.16;

            let r = (7.0 + glow1 * 245.0 + glow2 * 29.0).min(255.0) as u8;
            let g = (8.0 + glow1 * 48.0 + glow2 * 155.0).min(255.0) as u8;
            let b = (11.0 + glow1 * 3.0 + glow2 * 240.0).min(255.0) as u8;
            img.put_pixel(x, y, Rgba([r, g, b, 255]));
        }
    }

    img
}

fn draw_card_frame(img: &mut RgbaImage) {
    let frame = Rect {
        x: 42,
        y: 38,
        w: 1116,
        h: 554,
    };
    fill_rounded_rect(img, frame.x, frame.y, frame.w, frame.h, 28.0, [17, 19, 24, 244]);
    stroke_rounded_rect(img, frame, 28.0, 1.5, [44, 48, 56, 255]);
    // Crisp top molten ember-to-blue highlight bar
    draw_horizontal_gradient(
        img,
        Rect {
            x: 72,
            y: 38,
            w: 1056,
            h: 4,
        },
        [[245, 48, 3], [255, 122, 69], [29, 155, 240]],
    );
}

fn draw_banner_gradient(img: &mut RgbaImage, x: i32, y: i32, w: i32, h: i32) {
    let r = 22.0;
    for py in 0..h {
        for px in 0..w {
            let t = px as f32 / (w.max(1) as f32);
            let a = rounded_rect_alpha(px as f32, py as f32, w as f32, h as f32, r);
            if a <= 0.0 {
                continue;
            }
            let (c1, c2, lt) = if t < 0.5 {
                ([95.0, 26.0, 14.0], [22.0, 24.0, 30.0], t * 2.0)
            } else {
                ([22.0, 24.0, 30.0], [18.0, 68.0, 104.0], (t - 0.5) * 2.0)
            };
            let rgb = [
                (c1[0] + (c2[0] - c1[0]) * lt) as u8,
                (c1[1] + (c2[1] - c1[1]) * lt) as u8,
                (c1[2] + (c2[2] - c1[2]) * lt) as u8,
            ];
            blend_pixel(img, x + px, y + py, rgb, a);
        }
    }
}

fn draw_horizontal_gradient(img: &mut RgbaImage, rect: Rect, stops: [[u8; 3]; 3]) {
    let [left, mid, right] = stops;
    for px in 0..rect.w {
        let t = px as f32 / (rect.w.max(1) as f32);
        let (a, b, lt) = if t < 0.5 {
            (left, mid, t * 2.0)
        } else {
            (mid, right, (t - 0.5) * 2.0)
        };
        let rgb = [
            (a[0] as f32 + (b[0] as f32 - a[0] as f32) * lt) as u8,
            (a[1] as f32 + (b[1] as f32 - a[1] as f32) * lt) as u8,
            (a[2] as f32 + (b[2] as f32 - a[2] as f32) * lt) as u8,
        ];
        for py in 0..rect.h {
            blend_pixel(img, rect.x + px, rect.y + py, rgb, 0.92);
        }
    }
}

fn draw_avatar(img: &mut RgbaImage, x: i32, y: i32, size: i32, name: &str, handle: &str, avatar: Option<&RgbaImage>) {
    let radius = size as f32 / 2.0;
    if let Some(av) = avatar {
        blit_image_rounded(img, av, x, y, size, size, radius);
        return;
    }

    const PALETTES: [([u8; 3], [u8; 3]); 6] = [
        ([245, 48, 3], [255, 122, 69]),
        ([29, 155, 240], [99, 102, 241]),
        ([16, 185, 129], [14, 165, 233]),
        ([168, 85, 247], [236, 72, 153]),
        ([245, 158, 11], [239, 68, 68]),
        ([6, 182, 212], [59, 130, 246]),
    ];

    let mut hash: i32 = 0;
    for ch in handle.chars() {
        hash = hash.wrapping_mul(31).wrapping_add(ch as i32);
    }
    let (c1, c2) = PALETTES[hash.unsigned_abs() as usize % PALETTES.len()];

    for py in 0..size {
        for px in 0..size {
            let a = rounded_rect_alpha(px as f32, py as f32, size as f32, size as f32, radius);
            if a <= 0.0 {
                continue;
            }
            let t = ((px + py) as f32 / ((size * 2).max(1) as f32)).clamp(0.0, 1.0);
            let rgb = [
                (c1[0] as f32 + (c2[0] as f32 - c1[0] as f32) * t) as u8,
                (c1[1] as f32 + (c2[1] as f32 - c1[1] as f32) * t) as u8,
                (c1[2] as f32 + (c2[2] as f32 - c1[2] as f32) * t) as u8,
            ];
            blend_pixel(img, x + px, y + py, rgb, a);
        }
    }

    let initials: String = name
        .split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    let initials = if initials.is_empty() {
        handle.chars().take(2).collect::<String>().to_ascii_uppercase()
    } else {
        initials
    };

    let font_px = (size as f32) * 0.42;
    let tw = measure_text(&initials, font_px, FontWeight::ExtraBold);
    let tx = x as f32 + (size as f32 - tw) / 2.0;
    let ty = y as f32 + (size as f32 * 0.65);
    draw_text(img, &initials, tx, ty, font_px, FontWeight::ExtraBold, [255, 255, 255]);
}

fn draw_verified_badge(img: &mut RgbaImage, cx: i32, cy: i32, kind: VerifiedKind) {
    let color = match kind {
        VerifiedKind::Dev => [245, 48, 3],
        VerifiedKind::Gold => [245, 158, 11],
        VerifiedKind::Blue => [29, 155, 240],
        VerifiedKind::None => return,
    };
    let r = 13.0_f32;
    for dy in -15..=15 {
        for dx in -15..=15 {
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            let a = (r + 0.7 - d).clamp(0.0, 1.0);
            if a > 0.0 {
                blend_pixel(img, cx + dx, cy + dy, color, a);
            }
        }
    }
    // Crisp white checkmark
    draw_thick_segment(
        img,
        (cx - 5) as f32,
        (cy + 1) as f32,
        (cx - 1) as f32,
        (cy + 5) as f32,
        2.2,
        [255, 255, 255],
    );
    draw_thick_segment(
        img,
        (cx - 1) as f32,
        (cy + 5) as f32,
        (cx + 6) as f32,
        (cy - 4) as f32,
        2.2,
        [255, 255, 255],
    );
}

fn draw_thick_segment(img: &mut RgbaImage, x1: f32, y1: f32, x2: f32, y2: f32, half_width: f32, color: [u8; 3]) {
    let min_x = (x1.min(x2) - half_width - 2.0).floor() as i32;
    let max_x = (x1.max(x2) + half_width + 2.0).ceil() as i32;
    let min_y = (y1.min(y2) - half_width - 2.0).floor() as i32;
    let max_y = (y1.max(y2) + half_width + 2.0).ceil() as i32;
    let vx = x2 - x1;
    let vy = y2 - y1;
    let len_sq = (vx * vx + vy * vy).max(0.001);

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let t = (((px as f32 - x1) * vx + (py as f32 - y1) * vy) / len_sq).clamp(0.0, 1.0);
            let proj_x = x1 + t * vx;
            let proj_y = y1 + t * vy;
            let dist = ((px as f32 - proj_x).powi(2) + (py as f32 - proj_y).powi(2)).sqrt();
            let a = (half_width + 0.6 - dist).clamp(0.0, 1.0);
            if a > 0.0 {
                blend_pixel(img, px, py, color, a);
            }
        }
    }
}

fn blit_rgba(dst: &mut RgbaImage, src: &RgbaImage, x: i32, y: i32, target_w: u32, target_h: u32) {
    let resized = if src.width() == target_w && src.height() == target_h {
        src.clone()
    } else {
        image::imageops::resize(src, target_w, target_h, FilterType::Lanczos3)
    };
    for py in 0..target_h {
        for px in 0..target_w {
            let p = resized.get_pixel(px, py);
            if p[3] == 0 {
                continue;
            }
            blend_pixel(
                dst,
                x + px as i32,
                y + py as i32,
                [p[0], p[1], p[2]],
                p[3] as f32 / 255.0,
            );
        }
    }
}

fn blit_image_rounded(dst: &mut RgbaImage, src: &RgbaImage, x: i32, y: i32, w: i32, h: i32, radius: f32) {
    let (sw, sh) = (src.width() as f32, src.height() as f32);
    let (tw, th) = (w.max(1) as f32, h.max(1) as f32);
    let scale = (tw / sw).max(th / sh);
    let scaled_w = (sw * scale).ceil().max(tw) as u32;
    let scaled_h = (sh * scale).ceil().max(th) as u32;
    let resized = image::imageops::resize(src, scaled_w, scaled_h, FilterType::Lanczos3);
    let crop_x = (scaled_w.saturating_sub(w as u32)) / 2;
    let crop_y = (scaled_h.saturating_sub(h as u32)) / 2;

    for py in 0..h {
        for px in 0..w {
            let mask_a = rounded_rect_alpha(px as f32, py as f32, tw, th, radius);
            if mask_a <= 0.0 {
                continue;
            }
            let p = resized.get_pixel(crop_x + px as u32, crop_y + py as u32);
            let alpha = mask_a * (p[3] as f32 / 255.0);
            blend_pixel(dst, x + px, y + py, [p[0], p[1], p[2]], alpha);
        }
    }
}

fn load_local_image(url: &str) -> Option<RgbaImage> {
    if let Some(gif_name) = url.strip_prefix("/gifs/") {
        let bytes = hot_cache::get_static_gif(gif_name)?;
        return image::load_from_memory(&bytes).ok().map(|im| im.to_rgba8());
    }

    if let Some(rel) = url.strip_prefix("/storage/") {
        if rel.is_empty() || rel.contains("..") || rel.starts_with('/') {
            return None;
        }
        let path: PathBuf = laravel::config().app.storage_path("app/public").join(rel);
        let bytes = std::fs::read(path).ok()?;
        return image::load_from_memory(&bytes).ok().map(|im| im.to_rgba8());
    }

    None
}

fn rounded_rect_alpha(px: f32, py: f32, w: f32, h: f32, r: f32) -> f32 {
    let r = r.min(w * 0.5).min(h * 0.5);
    let cx = px + 0.5;
    let cy = py + 0.5;
    let qx = (cx - w * 0.5).abs() - (w * 0.5 - r);
    let qy = (cy - h * 0.5).abs() - (h * 0.5 - r);
    let dist = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
    (0.5 - dist).clamp(0.0, 1.0)
}

fn fill_rect(img: &mut RgbaImage, x: i32, y: i32, w: i32, h: i32, color: [u8; 4]) {
    let alpha = color[3] as f32 / 255.0;
    for py in 0..h {
        for px in 0..w {
            blend_pixel(img, x + px, y + py, [color[0], color[1], color[2]], alpha);
        }
    }
}

fn fill_rounded_rect(img: &mut RgbaImage, x: i32, y: i32, w: i32, h: i32, r: f32, color: [u8; 4]) {
    let base_a = color[3] as f32 / 255.0;
    for py in 0..h {
        for px in 0..w {
            let a = rounded_rect_alpha(px as f32, py as f32, w as f32, h as f32, r) * base_a;
            if a > 0.0 {
                blend_pixel(img, x + px, y + py, [color[0], color[1], color[2]], a);
            }
        }
    }
}

fn stroke_rounded_rect(img: &mut RgbaImage, rect: Rect, r: f32, thickness: f32, color: [u8; 4]) {
    let base_a = color[3] as f32 / 255.0;
    let wf = rect.w as f32;
    let hf = rect.h as f32;
    let r = r.min(wf * 0.5).min(hf * 0.5);
    for py in 0..rect.h {
        for px in 0..rect.w {
            let cx = px as f32 + 0.5;
            let cy = py as f32 + 0.5;
            let qx = (cx - wf * 0.5).abs() - (wf * 0.5 - r);
            let qy = (cy - hf * 0.5).abs() - (hf * 0.5 - r);
            let dist = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
            let edge = (0.5 - (dist + thickness * 0.5).abs() + thickness * 0.5).clamp(0.0, 1.0);
            let a = edge * base_a;
            if a > 0.0 {
                blend_pixel(img, rect.x + px, rect.y + py, [color[0], color[1], color[2]], a);
            }
        }
    }
}

fn blend_pixel(img: &mut RgbaImage, x: i32, y: i32, color: [u8; 3], alpha: f32) {
    if x < 0 || y < 0 || x >= img.width() as i32 || y >= img.height() as i32 || alpha <= 0.0 {
        return;
    }
    let a = alpha.clamp(0.0, 1.0);
    let dst = img.get_pixel_mut(x as u32, y as u32);
    let inv = 1.0 - a;
    dst[0] = (color[0] as f32 * a + dst[0] as f32 * inv).round().clamp(0.0, 255.0) as u8;
    dst[1] = (color[1] as f32 * a + dst[1] as f32 * inv).round().clamp(0.0, 255.0) as u8;
    dst[2] = (color[2] as f32 * a + dst[2] as f32 * inv).round().clamp(0.0, 255.0) as u8;
    dst[3] = 255;
}

fn sanitize_renderable(text: &str, font: &FontRef<'static>) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if ch == '\n' || ch == '\r' || ch == '\t' || ch == ' ' {
            out.push(ch);
            continue;
        }
        if font.glyph_id(ch) != GlyphId(0) {
            out.push(ch);
        }
    }
    out
}

fn measure_text(text: &str, px: f32, weight: FontWeight) -> f32 {
    let font = font_for(weight);
    let scaled = font.as_scaled(PxScale::from(px));
    let mut width = 0.0_f32;
    let mut prev: Option<GlyphId> = None;
    for ch in text.chars() {
        let gid = font.glyph_id(ch);
        if gid == GlyphId(0) && !ch.is_whitespace() {
            continue;
        }
        if let Some(p) = prev {
            width += scaled.kern(p, gid);
        }
        width += scaled.h_advance(gid);
        prev = Some(gid);
    }
    width
}

fn draw_text(
    img: &mut RgbaImage,
    text: &str,
    x: f32,
    baseline_y: f32,
    px: f32,
    weight: FontWeight,
    color: [u8; 3],
) -> f32 {
    let font = font_for(weight);
    let scaled = font.as_scaled(PxScale::from(px));
    let mut cursor_x = x;
    let mut prev: Option<GlyphId> = None;

    for ch in text.chars() {
        let gid = font.glyph_id(ch);
        if gid == GlyphId(0) && !ch.is_whitespace() {
            continue;
        }
        if let Some(p) = prev {
            cursor_x += scaled.kern(p, gid);
        }
        let glyph = gid.with_scale_and_position(PxScale::from(px), point(cursor_x, baseline_y));
        if let Some(outlined) = font.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            outlined.draw(|gx, gy, cov| {
                let px_x = bounds.min.x as i32 + gx as i32;
                let px_y = bounds.min.y as i32 + gy as i32;
                blend_pixel(img, px_x, px_y, color, cov);
            });
        }
        cursor_x += scaled.h_advance(gid);
        prev = Some(gid);
    }

    cursor_x
}

fn draw_rich_wrapped_text(img: &mut RgbaImage, text: &str, block: TextBlock) -> f32 {
    let font = font_for(block.weight);
    let cleaned = sanitize_renderable(text, font);
    let space_w = measure_text(" ", block.px, block.weight);

    let mut lines: Vec<Vec<String>> = Vec::new();
    let mut truncated = false;

    'paragraphs: for paragraph in cleaned.lines() {
        let words: Vec<&str> = paragraph.split_whitespace().collect();
        if words.is_empty() {
            if !lines.is_empty() && lines.len() < block.max_lines {
                lines.push(Vec::new());
            }
            continue;
        }

        let mut current: Vec<String> = Vec::new();
        let mut current_w = 0.0_f32;

        for word in words {
            let word_w = measure_text(word, block.px, block.weight);
            let needed = if current.is_empty() {
                word_w
            } else {
                current_w + space_w + word_w
            };

            if needed <= block.max_width || current.is_empty() {
                let piece = if word_w > block.max_width {
                    fit_word(word, block.max_width, block.px, block.weight)
                } else {
                    word.to_owned()
                };
                current_w = if current.is_empty() {
                    measure_text(&piece, block.px, block.weight)
                } else {
                    current_w + space_w + measure_text(&piece, block.px, block.weight)
                };
                current.push(piece);
            } else {
                lines.push(current);
                if lines.len() >= block.max_lines {
                    truncated = true;
                    break 'paragraphs;
                }
                let piece = if word_w > block.max_width {
                    fit_word(word, block.max_width, block.px, block.weight)
                } else {
                    word.to_owned()
                };
                current_w = measure_text(&piece, block.px, block.weight);
                current = vec![piece];
            }
        }

        if !current.is_empty() {
            if lines.len() >= block.max_lines {
                truncated = true;
                break 'paragraphs;
            }
            lines.push(current);
        }
    }

    if truncated && let Some(last) = lines.last_mut() {
        if let Some(last_word) = last.last_mut() {
            let trimmed = last_word.trim_end_matches(|c: char| !c.is_alphanumeric());
            *last_word = format!("{trimmed}...");
        } else {
            last.push("...".to_owned());
        }
    }

    let mut y = block.y;
    for line in &lines {
        let mut cx = block.x;
        for (idx, word) in line.iter().enumerate() {
            if idx > 0 {
                cx += space_w;
            }
            let is_accent = (word.starts_with('#') || word.starts_with('@')) && word.len() > 1;
            let color = if is_accent { [29, 155, 240] } else { block.color };
            cx = draw_text(img, word, cx, y, block.px, block.weight, color);
        }
        y += block.line_height;
    }

    y
}

fn fit_word(word: &str, max_width: f32, px: f32, weight: FontWeight) -> String {
    let mut out = String::new();
    for ch in word.chars() {
        let mut next = out.clone();
        next.push(ch);
        next.push_str("...");
        if measure_text(&next, px, weight) > max_width {
            break;
        }
        out.push(ch);
    }
    if out.is_empty() {
        "...".to_owned()
    } else {
        format!("{out}...")
    }
}

fn truncate_chars(text: &str, max: usize) -> String {
    let count = text.chars().count();
    if count <= max {
        text.to_owned()
    } else {
        let prefix: String = text.chars().take(max.saturating_sub(1)).collect();
        format!("{}...", prefix.trim_end())
    }
}

fn format_compact(n: i64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}
