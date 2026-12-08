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

pub(super) fn parse(raw: &str) -> Profile {
    let mut selected = 0;
    for name in raw.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(i) = GROUPS
            .iter()
            .position(|(group, _)| group.eq_ignore_ascii_case(name))
        {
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
        assert_eq!(parse("").value("motion_blur"), None);
        let profile = parse(" WATER, geometry,water ");
        assert_eq!(profile.value("water_reflection_res_x"), Some("256"));
        assert_eq!(profile.value("grass_lod"), Some("0.25"));
        assert_eq!(profile.value("motion_blur"), None);
        assert_eq!(profile.value("rt_dynamic_shadows"), None);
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
