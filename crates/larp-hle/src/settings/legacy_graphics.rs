//! Launch-only overrides. All values are existing title settings; a group
//! must never guess numeric values below a quality enum's real minimum.

const GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "geometry",
        &[
            ("grass_lod", "0.25"),
            ("object_detail_distance", "0.25"),
            ("small_cull_threshold", "4"),
            ("vehicle_hd_count", "1"),
            ("tree_quality", "low"),
            ("tree_tessellation_enabled", "off"),
        ],
    ),
    (
        "textures",
        &[
            ("texture_distance_all", "0.25"),
            ("texture_distance_buildings", "0.25"),
            ("texture_distance_objects", "0.25"),
            ("decoration_texture_shift", "3"),
            ("texture_upgrades_a_frame", "1"),
            ("people_texture_limit", "low"),
            ("vehicle_texture_limit", "low"),
        ],
    ),
    (
        "shadows",
        &[
            ("directional_shadow_quality", "low"),
            ("local_shadow_quality", "low"),
            ("shadow_grass_shadows", "low"),
            ("shadow_long_shadows", "off"),
            ("shadow_particle_shadows", "off"),
            ("shadow_soft_shadows", "low"),
        ],
    ),
    (
        "effects",
        &[
            ("motion_blur", "off"),
            ("particle_quality", "low"),
            ("volumetrics_quality", "low"),
            ("volumetrics_raymarch_resolution_unclamped", "off"),
            ("map_msaa", "off"),
        ],
    ),
    (
        "water",
        &[
            ("water_quality", "low"),
            ("water_reflection_res_x", "256"),
            ("water_reflection_res_y", "128"),
            ("water_reflection_ssr", "off"),
            ("water_tessellation_quality", "low"),
            ("mirror_quality", "low"),
            ("reflection_quality", "low"),
        ],
    ),
    ("render-half", &[("scaling_mode", "1/2")]),
    (
        "rt-min",
        &[
            ("rt_directional_shadows", "low"),
            ("rt_local_shadows", "low"),
            ("rt_lod_light_shadows", "off"),
            ("rt_dynamic_shadows", "off"),
            ("bvh_quality", "low"),
            ("ssro_sample_count", "1"),
        ],
    ),
    (
        "ultra-low-post",
        &[
            ("taa", "0"),
            ("decal_quality", "low"),
            ("deepsurface_quality", "low"),
            ("alpha_transmission", "low"),
            ("pom_quality", "low"),
            ("hair_simulation_quality", "low"),
            ("imposter_quality", "low"),
            ("water_simulation_quality", "low"),
            ("water_surface_wave_sim_quality", "low"),
            ("water_lighting_quality", "low"),
        ],
    ),
    (
        "single-queue",
        &[
            ("async_compute_enabled", "off"),
            ("transfer_queues_enabled", "off"),
        ],
    ),
    (
        "shadow-extra",
        &[
            ("directional_screen_space_shadow_quality", "0"),
            ("shadow_alpha_shadow_quality", "low"),
            ("shadow_alpha_tinted_shadows", "off"),
            ("world_height_shadow_quality", "0"),
        ],
    ),
    (
        "cheap-volumetrics",
        &[
            ("volumetrics_lighting_quality", "low"),
            ("lens_flares_screen_res_div_exponent", "4"),
            ("subsurface_scatter_quality", "low"),
        ],
    ),
];

pub(super) struct Profile(u16);

pub(super) fn from_environment() -> Profile {
    let raw = std::env::var("LARP_LEGACY_GRAPHICS").unwrap_or_default();
    let warp = matches!(std::env::var("LARP_WARP").as_deref(), Ok("1" | "bundled" | "system"));
    parse(&raw, warp)
}

fn parse(raw: &str, warp: bool) -> Profile {
    let mut selected = 0;
    for name in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(i) = GROUPS
            .iter()
            .position(|(group, _)| group.eq_ignore_ascii_case(name))
        {
            if !warp && matches!(GROUPS[i].0, "rt-min" | "ultra-low-post" | "single-queue") {
                tracing::warn!("LARP_LEGACY_GRAPHICS: group {name:?} requires WARP, ignored");
                continue;
            }
            selected |= 1 << i;
        } else {
            tracing::warn!("LARP_LEGACY_GRAPHICS: unknown group {name:?}, ignored");
        }
    }
    Profile(selected)
}

impl Profile {
    pub(super) fn value(&self, key: &str) -> Option<&'static str> {
        GROUPS
            .iter()
            .enumerate()
            .filter(|(i, _)| self.0 & (1 << i) != 0)
            .find_map(|(_, (_, fields))| fields.iter().find_map(|&(k, v)| (k == key).then_some(v)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_are_independent_and_opt_in() {
        assert_eq!(parse("", true).value("motion_blur"), None);
        let profile = parse(" WATER, geometry,water ", true);
        assert_eq!(profile.value("water_reflection_res_x"), Some("256"));
        assert_eq!(profile.value("grass_lod"), Some("0.25"));
        assert_eq!(profile.value("motion_blur"), None);
        assert_eq!(profile.value("rt_dynamic_shadows"), None);
    }

    #[test]
    fn new_groups_are_independent_and_only_apply_to_warp() {
        let all = "RT-MIN,ultra-low-post,single-queue,water";
        let hardware = parse(all, false);
        assert_eq!(hardware.value("rt_dynamic_shadows"), None);
        assert_eq!(hardware.value("taa"), None);
        assert_eq!(hardware.value("transfer_queues_enabled"), None);
        assert_eq!(hardware.value("water_quality"), Some("low"));
        let rt = parse("rt-min", true);
        assert_eq!(rt.value("rt_dynamic_shadows"), Some("off"));
        assert_eq!(rt.value("taa"), None);
        assert_eq!(rt.value("scaling_mode"), None);
        let warp = parse(all, true);
        assert_eq!(warp.value("taa"), Some("0"));
        assert_eq!(warp.value("transfer_queues_enabled"), Some("off"));
        assert_eq!(warp.value("scaling_mode"), None);
    }

    #[test]
    fn every_value_is_a_real_setting_choice_and_keys_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for (_, fields) in GROUPS {
            for &(key, value) in *fields {
                assert!(seen.insert(key), "duplicate key: {key}");
                let def = larp_game::settings::SETTINGS
                    .iter()
                    .find(|s| s.key == key)
                    .unwrap_or_else(|| panic!("missing setting: {key}"));
                assert!(
                    super::super::parse(def, value).flatten().is_some(),
                    "{key}={value}"
                );
                assert!(
                    def.env.is_none(),
                    "log attribution would need adjusting: {key}"
                );
            }
        }
    }
}
