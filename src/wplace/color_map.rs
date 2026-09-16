use std::collections::HashMap;

use lazy_static::lazy_static;

lazy_static! {
    pub(crate) static ref COLORS_MAP_VEC: Vec<(&'static str, (u8, u8, u8))> = vec![
        // ("Transparent", (0, 0, 0)),
        // ---v--- Free ---v---
        ("Black", (0, 0, 0)), // id=1
        ("Dark Gray", (60, 60, 60)),
        ("Gray", (120, 120, 120)),
        ("Light Gray", (210, 210, 210)),
        ("White", (255, 255, 255)),
        ("Deep Red", (96, 0, 24)),
        ("Red", (237, 28, 36)),
        ("Orange", (255, 127, 39)),
        ("Gold", (246, 170, 9)),
        ("Yellow", (249, 221, 59)),
        ("Light Yellow", (255, 250, 188)),
        ("Dark Green", (14, 185, 104)),
        ("Green", (19, 230, 123)),
        ("Light Green", (135, 255, 94)),
        ("Dark Teal", (12, 129, 110)),
        ("Teal", (16, 174, 166)),
        ("Light Teal", (19, 225, 190)),
        ("Dark Blue", (40, 80, 158)),
        ("Blue", (64, 147, 228)),
        ("Cyan", (96, 247, 242)),
        ("Indigo", (107, 80, 246)),
        ("Light Indigo", (153, 177, 251)),
        ("Dark Purple", (120, 12, 153)),
        ("Purple", (170, 56, 185)),
        ("Light Purple", (224, 159, 249)),
        ("Dark Pink", (203, 0, 122)),
        ("Pink", (236, 31, 128)),
        ("Light Pink", (243, 141, 169)),
        ("Dark Brown", (104, 70, 52)),
        ("Brown", (149, 104, 42)),
        ("Beige", (248, 178, 119)), // id=31
        // ---^--- Free ---^---
        // ---v--- Paid ---v---
        ("Medium Gray", (170, 170, 170)), // id=32
        ("Dark Red", (165, 14, 30)),
        ("Light Red", (250, 128, 114)),
        ("Dark Orange", (228, 92, 26)),
        ("Light Tan", (214, 181, 148)),
        ("Dark Goldenrod", (156, 132, 49)),
        ("Goldenrod", (197, 173, 49)),
        ("Light Goldenrod", (232, 212, 95)),
        ("Dark Olive", (74, 107, 58)),
        ("Olive", (90, 148, 74)),
        ("Light Olive", (132, 197, 115)),
        ("Dark Cyan", (15, 121, 159)),
        ("Light Cyan", (187, 250, 242)),
        ("Light Blue", (125, 199, 255)),
        ("Dark Indigo", (77, 49, 184)),
        ("Dark Slate Blue", (74, 66, 132)),
        ("Slate Blue", (122, 113, 196)),
        ("Light Slate Blue", (181, 174, 241)),
        ("Light Brown", (219, 164, 99)),
        ("Dark Beige", (209, 128, 81)),
        ("Light Beige", (255, 197, 165)),
        ("Dark Peach", (155, 82, 73)),
        ("Peach", (209, 128, 120)),
        ("Light Peach", (250, 182, 164)),
        ("Dark Tan", (123, 99, 82)),
        ("Tan", (156, 132, 107)),
        ("Dark Slate", (51, 57, 65)),
        ("Slate", (109, 117, 141)),
        ("Light Slate", (179, 185, 209)),
        ("Dark Stone", (109, 100, 63)),
        ("Stone", (148, 140, 107)),
        ("Light Stone", (205, 197, 158)), // id=63
        // ---^--- Paid ---^---
    ];

    pub(crate) static ref COLORS_MAP: HashMap<&'static str, (u8, u8, u8)> = {
        COLORS_MAP_VEC
            .iter()
            .cloned()
            .collect::<HashMap<&'static str, (u8, u8, u8)>>()
    };
}

fn color_distance(c1: (u8, u8, u8), c2: (u8, u8, u8)) -> u32 {
    (c1.0 as i32 - c2.0 as i32).pow(2) as u32
        + (c1.1 as i32 - c2.1 as i32).pow(2) as u32
        + (c1.2 as i32 - c2.2 as i32).pow(2) as u32
}

pub(crate) fn find_color_name(pixel: &image::Rgba<u8>) -> &'static str {
    if pixel[3] == 0 {
        return "Transparent";
    }

    let rgb = (pixel[0], pixel[1], pixel[2]);
    if let Some((name, _)) = COLORS_MAP.iter().find(|(_, value)| **value == rgb) {
        return name;
    }

    // not found, find the closest one
    let mut closest_name = "";
    let mut closest_distance = u32::MAX;
    for (name, &value) in COLORS_MAP.iter() {
        let dist = color_distance(rgb, value);
        if dist < closest_distance {
            closest_distance = dist;
            closest_name = name;
        }
    }
    closest_name
}
