//! Pure-Rust catalog, watchlist, and survival challenge logic for the @Embr landing page.

pub const CHANNEL_NAME: &str = "Embr";
pub const HANDLE: &str = "@Embr";
pub const TAGLINE: &str = "Hey there, I'm Embr 🔥 I make videos about games that I love!";
pub const CHANNEL_ID: &str = "UCA84REqrdp0iCjMuqvmP0SA";
pub const CHANNEL_URL: &str = "https://youtube.com/@embr";
pub const MEMBERSHIP_URL: &str = "https://www.youtube.com/@embr/join";
pub const TWITCH_URL: &str = "https://www.twitch.tv/embrplays";
pub const PATREON_URL: &str = "https://www.patreon.com/embrplays";
pub const LINKTREE_URL: &str = "https://linktr.ee/embrplays";
pub const EMAIL: &str = "embr@embrplays.com";

pub const CATEGORIES: &[&str] = &[
    "All",
    "Louisville Siege",
    "Brandenburg & Irvington",
    "1994 Milestone",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoEntry {
    pub id: u32,
    pub video_id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
    pub published: &'static str,
    pub duration_mins: u32,
    pub summary: &'static str,
}

pub const VIDEOS: &[VideoEntry] = &[
    VideoEntry {
        id: 1,
        video_id: "Qmz9OwjOz-E",
        title: "🔴 Project Zomboid | Tackling Louisville! 8+ Month Character! !pb",
        category: "Louisville Siege",
        published: "2026-12-26",
        duration_mins: 260,
        summary: "8+ month vanilla survivor pushing deeper into Louisville.",
    },
    VideoEntry {
        id: 2,
        video_id: "BafNdhNEVGc",
        title: "🔴 Project Zomboid | Tackling Louisville! 7+ Month Character! !pb",
        category: "Louisville Siege",
        published: "2026-12-24",
        duration_mins: 265,
        summary: "High-stakes Louisville scavenging and horde clearing on month 7.",
    },
    VideoEntry {
        id: 3,
        video_id: "3hE1samw2tk",
        title: "🔴 Project Zomboid | Entering Louisville! 7+ Month Character! !pb",
        category: "Louisville Siege",
        published: "2026-12-23",
        duration_mins: 267,
        summary: "Breaching the Louisville perimeter gates in the 1-year vanilla run.",
    },
    VideoEntry {
        id: 4,
        video_id: "auJEVULEYk0",
        title: "🔴 Project Zomboid | 7+ Month Character! Road to Louisville? !pb",
        category: "Louisville Siege",
        published: "2026-12-21",
        duration_mins: 276,
        summary: "Final convoy prep and gear checks on the road to Louisville.",
    },
    VideoEntry {
        id: 5,
        video_id: "qjDEmFFofuU",
        title: "🔴 Project Zomboid | 6+ Month Character! Base Improvement?",
        category: "Brandenburg & Irvington",
        published: "2026-12-14",
        duration_mins: 250,
        summary: "Fortifying defenses, organizing loot, and upgrading the main base.",
    },
    VideoEntry {
        id: 6,
        video_id: "XMI_s9ZYZp4",
        title: "🔴 Project Zomboid | 6+ Month Character! Brandenburg Community Center!",
        category: "Brandenburg & Irvington",
        published: "2026-12-11",
        duration_mins: 247,
        summary: "Clearing the Brandenburg Community Center on a 6+ month character.",
    },
    VideoEntry {
        id: 7,
        video_id: "_-txTj4xQvY",
        title: "🔴 Project Zomboid | 6+ Month Character! Clearing Irvington?",
        category: "Brandenburg & Irvington",
        published: "2026-12-07",
        duration_mins: 259,
        summary: "Methodical town-clearing run through Irvington without mods.",
    },
    VideoEntry {
        id: 8,
        video_id: "JcLaYVrJygE",
        title: "🔴 Project Zomboid | Happy 1994!! 6 Months Into 1 Year Vanilla Run",
        category: "1994 Milestone",
        published: "2026-11-13",
        duration_mins: 247,
        summary: "Ringing in 1994 at the halfway mark of the 1-year vanilla challenge.",
    },
];

pub const CHALLENGES: &[&str] = &[
    "1-Year Vanilla Rule: survive without quality-of-life mods and track every month in Knox 🔥",
    "Louisville Prep: pack spare crowbars, suture needles, and canned food before the gate 🧟",
    "Mechanics Deep-Dive: test one hidden crafting or combat mechanic before your next run 🔧",
    "Valheim Build Check: reinforce your perimeter wall and restock mead before nightfall ⛏️",
    "Subnautica Dive: craft an extra oxygen tank and beacon before exploring the deep trench 🌊",
    "Twitch Orbit: drop by twitch.tv/embrplays and ask about the current 1-year run stats 📺",
    "Base Improvement: organize your tool crates and repair every vehicle in the compound 🚗",
    "Flame Badge Check: support Embr on YouTube Memberships or Patreon for bonus perks ❤️",
];

/// Filters videos by category ("All" or empty returns all) and case-insensitive substring query.
pub fn filter_videos(category: &str, query: &str) -> Vec<&'static VideoEntry> {
    let q = query.trim().to_ascii_lowercase();
    VIDEOS
        .iter()
        .filter(|v| {
            let cat_ok = category.is_empty()
                || category.eq_ignore_ascii_case("all")
                || v.category.eq_ignore_ascii_case(category);
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            v.title.to_ascii_lowercase().contains(&q)
                || v.category.to_ascii_lowercase().contains(&q)
                || v.summary.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Returns a JSON array of matching videos.
pub fn videos_json(category: &str, query: &str) -> String {
    let rows: Vec<String> = filter_videos(category, query)
        .iter()
        .map(|v| {
            format!(
                "{{\"id\":{},\"video_id\":\"{}\",\"title\":\"{}\",\"category\":\"{}\",\"published\":\"{}\",\"duration_mins\":{},\"summary\":\"{}\"}}",
                v.id,
                esc(v.video_id),
                esc(v.title),
                esc(v.category),
                esc(v.published),
                v.duration_mins,
                esc(v.summary)
            )
        })
        .collect();
    format!("[{}]", rows.join(","))
}

/// Deduplicates valid video IDs from a comma-separated string and sums their durations.
pub fn watchlist_summary(ids_csv: &str) -> (usize, u32) {
    let mut seen: Vec<u32> = Vec::new();
    let mut total_mins: u32 = 0;

    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u32>() {
            if !seen.contains(&id) {
                if let Some(video) = VIDEOS.iter().find(|v| v.id == id) {
                    seen.push(id);
                    total_mins += video.duration_mins;
                }
            }
        }
    }
    (seen.len(), total_mins)
}

/// Returns `{"count":N,"total_mins":M}` for the given comma-separated watchlist IDs.
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    let (count, total_mins) = watchlist_summary(ids_csv);
    format!("{{\"count\":{count},\"total_mins\":{total_mins}}}")
}

/// Deterministically selects a survival challenge for the given seed.
pub fn survival_challenge(seed: u32) -> &'static str {
    CHALLENGES[(seed as usize) % CHALLENGES.len()]
}

/// Returns the category filter list as a JSON array.
pub fn categories_json() -> String {
    let rows: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", esc(c)))
        .collect();
    format!("[{}]", rows.join(","))
}

/// Maps viewport width in CSS pixels to a responsive screen tier.
pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=379 => "xs",
        380..=767 => "mobile",
        768..=1023 => "tablet",
        1024..=1599 => "desktop",
        _ => "ultrawide",
    }
}

/// Returns channel and social metadata as JSON.
pub fn channel_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"handle\":\"{}\",\"tagline\":\"{}\",\"channel_id\":\"{}\",\"youtube\":\"{}\",\"membership\":\"{}\",\"twitch\":\"{}\",\"patreon\":\"{}\",\"linktree\":\"{}\",\"email\":\"{}\"}}",
        esc(CHANNEL_NAME),
        esc(HANDLE),
        esc(TAGLINE),
        esc(CHANNEL_ID),
        esc(CHANNEL_URL),
        esc(MEMBERSHIP_URL),
        esc(TWITCH_URL),
        esc(PATREON_URL),
        esc(LINKTREE_URL),
        esc(EMAIL)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_videos_returned_for_all_or_empty() {
        assert_eq!(filter_videos("All", "").len(), VIDEOS.len());
        assert_eq!(filter_videos("", "").len(), VIDEOS.len());
    }

    #[test]
    fn category_and_search_filter_case_insensitive() {
        assert_eq!(filter_videos("louisville siege", "").len(), 4);
        assert_eq!(filter_videos("BRANDENBURG & IRVINGTON", "").len(), 3);
        assert_eq!(filter_videos("1994 Milestone", "").len(), 1);
        assert_eq!(filter_videos("All", "community center").len(), 1);
        assert_eq!(filter_videos("Louisville Siege", "entering").len(), 1);
        assert!(filter_videos("1994 Milestone", "louisville").is_empty());
    }

    #[test]
    fn video_ids_are_unique() {
        for v in VIDEOS {
            assert_eq!(VIDEOS.iter().filter(|x| x.id == v.id).count(), 1);
            assert_eq!(
                VIDEOS.iter().filter(|x| x.video_id == v.video_id).count(),
                1
            );
        }
    }

    #[test]
    fn watchlist_deduplicates_and_sums_minutes() {
        // ID 1 (260m) + ID 8 (247m), duplicate 1 ignored, invalid 999 & "bad" ignored
        assert_eq!(watchlist_summary("1, 8, 1, 999, bad"), (2, 507));
        assert_eq!(watchlist_summary(""), (0, 0));
        assert_eq!(
            watchlist_summary_json("6,8"),
            "{\"count\":2,\"total_mins\":494}"
        );
    }

    #[test]
    fn videos_json_is_valid_shape_and_escaped() {
        let j = videos_json("1994 Milestone", "1994");
        assert!(j.starts_with('[') && j.ends_with(']'));
        assert!(j.contains("\"video_id\":\"JcLaYVrJygE\""));
        assert_eq!(videos_json("Unknown", ""), "[]");
    }

    #[test]
    fn survival_challenge_wraps_deterministically() {
        assert_eq!(survival_challenge(0), CHALLENGES[0]);
        assert_eq!(
            survival_challenge(CHALLENGES.len() as u32),
            CHALLENGES[0]
        );
        assert_eq!(survival_challenge(3), CHALLENGES[3]);
    }

    #[test]
    fn channel_metadata_urls_are_verified() {
        let meta = channel_meta_json();
        assert!(meta.contains("@Embr"));
        assert!(meta.contains("UCA84REqrdp0iCjMuqvmP0SA"));
        assert!(CHANNEL_URL.starts_with("https://youtube.com/@embr"));
        assert!(MEMBERSHIP_URL.contains("/@embr/join"));
        assert!(TWITCH_URL.contains("twitch.tv/embrplays"));
        assert!(PATREON_URL.contains("patreon.com/embrplays"));
        assert!(LINKTREE_URL.contains("linktr.ee/embrplays"));
    }

    #[test]
    fn categories_and_viewport_tiers_work() {
        let cats = categories_json();
        assert!(cats.starts_with('[') && cats.contains("Louisville Siege"));
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");
    }
}
