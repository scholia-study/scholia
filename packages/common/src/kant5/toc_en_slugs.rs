//! English node slugs for the Religion translation edition, one per `toc`
//! entry in document order. Frozen: generated once from the English
//! front-matter labels (same slugify and counter-suffix rule as `toc`'s German
//! slugs), so later label edits never move URLs.

/// English slugs, one per `toc` entry, in document order.
pub const EN_SLUGS: &[&str] = &[
    "preface_to_the_first_edition",
    "preface_to_the_second_edition",
    "book_one_on_the_indwelling_of_the_evil_principle_beside_the_good_or_on_radical_evil_in_human_nature",
    "i_on_the_original_predisposition_to_the_good_in_human_nature",
    "ii_on_the_propensity_to_evil_in_human_nature",
    "iii_the_human_being_is_evil_by_nature",
    "iv_on_the_origin_of_evil_in_human_nature",
    "general_remark_on_the_restoration_of_the_original_predisposition_to_the_good_to_its_force",
    "book_two_on_the_struggle_of_the_good_principle_with_the_evil_one_for_dominion_over_the_human_being",
    "first_section_on_the_good_principle_s_legal_claim_to_dominion_over_the_human_being",
    "a_the_personified_idea_of_the_good_principle",
    "b_the_objective_reality_of_this_idea",
    "c_difficulties_against_the_reality_of_this_idea_and_their_resolution",
    "second_section_on_the_evil_principle_s_legal_claim_to_dominion_over_the_human_being_and_the_struggle_of_the_two_principles_with_each_other",
    "general_remark",
    "book_three_the_victory_of_the_good_principle_over_the_evil_one_and_the_founding_of_a_kingdom_of_god_on_earth",
    "first_division_a_philosophical_presentation_of_the_victory_of_the_good_principle_in_the_founding_of_a_kingdom_of_god_on_earth",
    "i_on_the_ethical_state_of_nature",
    "ii_the_human_being_ought_to_leave_the_ethical_state_of_nature_in_order_to_become_a_member_of_an_ethical_community",
    "iii_the_concept_of_an_ethical_community_is_the_concept_of_a_people_of_god_under_ethical_laws",
    "iv_the_idea_of_a_people_of_god_can_be_carried_out_under_human_arrangement_only_in_the_form_of_a_church",
    "v_the_constitution_of_every_church_always_proceeds_from_some_historical_revelational_faith_which_one_can_call_ecclesiastical_faith_and_this_is_best_grounded_on_a_holy_scripture",
    "vi_ecclesiastical_faith_has_pure_religious_faith_as_its_supreme_interpreter",
    "vii_the_gradual_transition_of_ecclesiastical_faith_to_the_sole_dominion_of_pure_religious_faith_is_the_approach_of_the_kingdom_of_god",
    "second_division_historical_presentation_of_the_gradual_founding_of_the_dominion_of_the_good_principle_on_earth",
    "general_remark_2",
    "book_four_on_service_and_counterfeit_service_under_the_dominion_of_the_good_principle_or_on_religion_and_clericalism",
    "part_one_on_the_service_of_god_in_a_religion_in_general",
    "part_one_first_section_the_christian_religion_as_natural_religion",
    "second_section_the_christian_religion_as_learned_religion",
    "part_two_on_the_counterfeit_service_of_god_in_a_statutory_religion",
    "1_on_the_general_subjective_ground_of_religious_delusion",
    "2_the_moral_principle_of_religion_opposed_to_religious_delusion",
    "3_on_clericalism_as_a_regime_in_the_counterfeit_service_of_the_good_principle",
    "4_on_the_guiding_thread_of_conscience_in_matters_of_faith",
    "general_remark_3",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_unique_slug_per_toc_entry() {
        assert_eq!(EN_SLUGS.len(), super::super::toc::toc_len());
        let unique: std::collections::HashSet<_> = EN_SLUGS.iter().collect();
        assert_eq!(unique.len(), EN_SLUGS.len());
    }
}
