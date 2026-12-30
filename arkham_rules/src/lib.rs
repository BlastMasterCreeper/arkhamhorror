//! Functional rules kernel — Data foundation + M2 Eff subset + initiation paths.
//!
//! Shape: `docs/design/37-world-structure.md` · World_FP: `docs/design/38-functional-data-world.md`.
//! Eff: `docs/design/25-functional-eff.md`.
//! Initiation paths: Constant additional-cost → alternate `PLAY_CARD`
//! (generic grants; Chuck Fast / −2 resources / +2 untyped skill_value).

pub mod act_agenda;
pub mod action;
pub mod amount;
pub mod attack;
pub mod black_market;
pub mod campaign;
pub mod catalog;
pub mod characteristic;
pub mod chaos;
pub mod cost;
pub mod damage;
pub mod deck;
pub mod defeat;
pub mod draw;
pub mod eligibility;
pub mod eliminate;
pub mod lead;
pub mod encounter;
pub mod evade;
pub mod location;
pub mod eff;
pub mod engage;
pub mod framework;
pub mod host;
pub mod initiation;
pub mod intent;
pub mod interaction;
pub mod ir;
pub mod legal;
pub mod choice;
pub mod mount;
pub mod prey;
pub mod priority;
pub mod query;
pub mod response;
pub mod rng;
pub mod initiation_pool;
pub mod restriction;
pub mod scenario;
pub mod seq;
pub mod skill_test;
pub mod slot;
pub mod world;
pub mod zone;

pub use act_agenda::{
    advance as act_agenda_advance, clear_all_doom, doom_in_play, flip_and_settle,
    mythos_doom_threshold_met, settle_flip_body, ActAgendaError, ActAgendaKind, ActAgendaPlaces,
    AdvanceReport, FlipBody, FlipSettleReport, ADVANCE_FLOW, ENCOUNTER_BACK_FLOW,
    RESOLVE_BACK_FLOW,
};
pub use action::{
    action_evade, action_fight, action_investigate, action_move, effect_move, is_location,
    read_skip_aoo, ActionError, ActionReport, ActionSkillSpec, MoveKind, MoveSpec,
};
pub use attack::{
    perform_attack, ready_engaged_enemies, resolve_aoo, settle_attack_target, AooReport,
    AttackError, AttackKind, AttackReport, AttackSpec,
};
pub use location::{
    is_unrevealed, maybe_reveal_on_enter, reveal_location, LocationError, RevealReport,
};
pub use amount::{
    apply_folds, assign, build_plan, settle_intents, AmountEffectShape, AmountLeg, AmountPlan,
    AmountPlanKind, AssignError, SettleError,
};
pub use cost::{
    exhaust_pay_intent, pack_exhaust_and_uses, uses_pay_intent, CostError,
};
pub use damage::{
    assign_candidates, assign_candidates_direct, card_assign_remaining, deal, deal_assignable,
    deal_assignable_bundle, deal_assignable_with_opts, deal_direct, deal_then_defeat,
    deal_then_defeat_routed, defeat_if_threshold, defeat_if_threshold_routed,
    register_assign_include_permit, Affliction, DamageError, DealAssignOpts, DealReport,
    DEAL_ASSIGNABLE_FLOW, DEAL_FLOW,
};
pub use defeat::{
    aftermath_after_defeat, check_threshold as defeat_check_threshold, defeat_by_effect,
    effective_health, effective_sanity, recheck_after_stat_change, threshold_cause, DefeatAftermath,
    DefeatCause, DefeatError, DefeatReport, InvestigatorDefeatSpec, STAT_HEALTH, STAT_SANITY,
};
pub use catalog::{Catalog, Flow};
pub use chaos::{
    apply_symbol_ability, ChaosBag, ChaosError, ChaosToken, SymbolApply, SymbolEffect,
    SymbolTable,
};
pub use characteristic::{
    definition_is_weakness, effective_keywords, effective_set, effective_traits,
    eval_pred as eval_char_pred, experience_level, filter_cards, has_effective,
    has_effective_keyword, has_effective_trait, has_gained, has_printed, is_weakness,
    printed_after_blank, routes_to_victory_display, vengeance_points, victory_points, BlankMask,
    BlankTable, CharPred, CharacteristicKind, DeckOptionRule, DefinitionTable, PrintedProfile,
    KIND_ABILITY, KIND_ICON, KIND_KEYWORD, KIND_TRAIT,
};
pub use deck::{
    validate_deck, validate_snapshot_decks, DeckValidationError, DeckValidationReport,
};
pub use eligibility::{
    attack_candidates, hand_discard_candidates, is_attack_candidate, is_hand_discard_candidate,
    HandDiscardMode,
};
pub use choice::{pick_one as choice_pick_one, AutoChoiceMode};
pub use prey::{
    filter_candidates as prey_filter_candidates, pick_who, prey_of, PreyInstruction, WhoPick,
};
pub use response::{
    collect_eligible, decide_join, first_fail_collect, lead_decider_id, load_pool_from_focus,
    offer_joins, passes_collect, prune_pool, run_response_window, sync_pool_to_focus,
    AbilityResponseMode, CollectCtx, CollectReport, GateFail, ResponseAbilityKind, ResponseEntry,
    ResponseFireBody, ResponsePool, ResponseRegistry, ResponseSpec, ResponseWindowOpts,
    WindowReport, ABILITY_RESOLVE_FLOW,
};
pub use initiation_pool::{
    candidates_from_paths, collect_eligible as collect_initiation_eligible,
    decide_join as decide_initiation_join, drive_player_window,
    first_fail_collect as first_fail_initiation_collect,
    lead_decider_id as initiation_lead_decider_id, load_pool_from_focus as load_initiation_pool_from_focus,
    offer_joins as offer_initiation_joins, passes_collect as passes_initiation_collect, pulse,
    prune_pool as prune_initiation_pool, run_player_window,
    sync_pool_to_focus as sync_initiation_pool_to_focus, CollectReport as InitiationCollectReport,
    GateFail as InitiationGateFail, InitiationCandidate, InitiationEntry, InitiationFireBody,
    InitiationOfferKind, InitiationPool, InitiationPoolEntry, InitiationRegistry, JoinError,
    PlayerWindowCtx, PlayerWindowOpts, PlayerWindowReport, PulseOutcome, INITIATION_RESOLVE_FLOW,
};
pub use draw::{
    draw_investigator, draw_investigator_by_places, draw_investigator_resolving_empty,
    empty_piles_defeated, DrawError, DrawInvestigatorSpec, DrawReport,
};
pub use eliminate::{
    after_eliminate_hooks, eliminate, eliminate_body, EliminateError, EliminateReport,
    EliminateSpec,
};
pub use lead::{
    current_lead, is_living_lead_candidate, maybe_reselect_lead_after_elimination,
    player_order_from_lead, seed_for_elimination, select_lead_random, set_lead,
    setup_choose_lead_random, sync_player_order_from_lead, LeadError, LeadReport,
    SETUP_CHOOSE_LEAD_STEP,
};
pub use scenario::{
    all_investigators_eliminated, current_resolution, enter_numbered_resolution,
    enter_resolution, enter_resolution_body, has_entered_resolution, maybe_enter_default_resolution,
    remaining_investigators, EnterResolutionReport, ResolutionId, ScenarioError,
    ENTER_RESOLUTION_FLOW, NO_RESOLUTION_VALUE, RESOLUTION_KEY, SCENARIO_RESOLUTION_STEP,
};
pub use campaign::{
    apply_setup_trauma, apply_setup_trauma_body, apply_setup_trauma_from_campaign,
    apply_trauma_delta, apply_xp_delta, arcane_applies, base_xp_cost, begin_purchase_window,
    check as campaign_check, check_notes, commit_campaign, cross_out as campaign_cross_out,
    deck_add, deck_count, deck_experience_total, deck_list_experience_total, deck_remove,
    earn_xp_fold_policy, earned_xp_for_investigator, enroll_investigator, example_taboo_xp_deltas,
    expire_purchase_pendings, fold_effective_xp_cost, forbid_earn_xp_policy, forbids_earn_xp,
    gathering_outcome_body, load_example_taboo_xp, myriad_purchase_ops, paid_xp_pips,
    printed_xp_cost, record_phrase, register_arcane_research, register_down_the_rabbit_hole,
    register_earn_xp_fold, register_forbid_earn_xp, register_xp_cost_fold,
    resolve_gathering_after_resolution, resolve_outcome, resolve_outcome_body, run_purchase_window,
    settle_purchase_window_body, settle_purchase_window_op, taboo_adjusted_pips,
    total_victory_display_points, trauma_marks_for_setup, victory_xp_base, victory_xp_earned,
    write_pelt_pending, xp_cost_fold_policy, ApplyTraumaReport, CampaignError, CampaignIntent,
    CampaignInvestigatorRecord, CampaignLog, CampaignLogEntry, CampaignState, DeckEntry,
    DeckMutateReport, OutcomeBody, OutcomeReport, PurchaseKind, PurchasePending,
    PurchaseSettleReport, PurchaseWindowQuotas, TraumaDeltaReport, UpgradeWindowOp,
    UpgradeWindowReport, XpCostFoldHits, XpCostModifiers, XpDeltaReport, APPLY_TRAUMA_FLOW,
    CAMPAIGN_NOTZ, CARD_ARCANE_RESEARCH, CARD_DOWN_THE_RABBIT_HOLE, CARD_PELT_SHIPMENT,
    CARD_SCAVENGING_TABOO_EXAMPLE, COND_ARCANE_SPELL_UPGRADE, COND_DTRH_NEW, COND_DTRH_UPGRADE,
    COND_PENDING_NEXT_NEW, DTRH_UPGRADE_QUOTA, FORBID_EARN_XP, PHRASE_HOUSE_BURNED,
    PHRASE_HOUSE_STILL_STANDING, PLACE_VICTORY_DISPLAY, PURCHASE_WINDOW_FLOW, RESOLVE_OUTCOME_FLOW,
    SCENARIO_GATHERING, SECTION_CAMPAIGN_NOTES, STAT_EARN_XP, STAT_XP_COST,
};
pub use engage::{
    after_created, after_created_at, blocks_auto_engage, clear_block_auto_engage, engage,
    engage_by_places, expand_enemy_keywords, fill_holes_at, holes_at_location, is_hole, is_massive,
    is_massive_virtually_engaged, massive_virtually_engaged_investigators, read_suppress_auto_engage,
    register_block_auto_engage, register_massive, scopes_from_intents,
    AutoEngageError, AutoEngageReport, EngageError, EngageMode, EngagePlacement, EngageReport,
    EngageSkip, EngageSpec,
};
pub use evade::{
    after_attempt_success as evade_after_attempt_success, automatically_evade, evade_effect,
    EvadeError, EvadeMode, EvadeReport, EvadeSpec, FLOW as EVADE_EFFECT_FLOW,
};
pub use framework::{
    advance as framework_advance, advance_resolving, auto_detect_turn_end,
    begin_round as framework_begin_round, begin_setup as framework_begin_setup,
    check_doom_threshold, check_hand_size, close_and_advance as framework_close_and_advance,
    close_player_window as framework_close_player_window, confirm_end_turn, draw_encounter_each,
    is_action_phase, on_action_completed, open_player_window as framework_open_player_window,
    place_mythos_doom, ready_all_in_play, refill_turn_actions, resolve_current_step,
    resolve_enemy_phase_attacks, run_round_to_end, start_investigator_turn, sync_player_order,
    upkeep_draw_and_resource, EncounterStepPlaces, FrameworkError, FwStep, InvestigatorStepPlaces,
    StepBodyError, StepBodyReport, StepCtx, BASE_ACTIONS,
};
pub use eff::{
    answer, draw_one_eff, eval_pred, plan, run_to_ask_or_done, step, AskRequest, Eff, PlanResult,
    Pred, StepResult,
};
pub use host::{
    AskDto, CommitReportDto, HostError, IntentDto, InteractionStepDto, RulesSession,
    StepOutcomeDto,
};
pub use ir::{
    build_action_window, card_zone_of, chaos_token_kind_str, engage_enemy_world, eval_expr, ir_eq,
    parse_chaos_token, resolve_location_of, shortest_location_distance, zone_class_of,
    zone_matches, IrAbility, IrCorpus, IrEnv, IrExecState, IrHook, IrLimit, IrLoadError,
    IrRunOutcome, IrStmt, IrVal, CANONICAL_IR_FILES,
};
pub use interaction::{
    auto_answer, decode_amount_allocations, decode_asset_control_place_index,
    decode_path_choice_index, decode_pay_contrib_allocations, decode_player_window_choice,
    decode_response_window_choice, encode_answer_for_memory, from_amount_plan,
    from_asset_control_place_request, from_entity_ids, from_initiation_candidates,
    from_initiation_pool, from_path_choice_request, from_pay_contrib_request,
    from_response_candidates, from_response_pool, from_slot_discard_request, preflight_request,
    project_view_state, validate_answer, validate_slot_discard_answer, AssignTargetDto,
    CardViewDto, ChaosBagViewDto, EngagementViewDto, EntityCandidateDto, InteractionAnswer,
    InteractionAnswerPayload, InteractionAuditEntry, InteractionError, InteractionPayload,
    InteractionRequest, InvestigatorViewDto, LocationViewDto, OptionChoiceDto, PreflightOutcome,
    QuantitySpec, SkillTestViewDto, ViewStateDto, WindowEntryDto,
};
pub use initiation::{
    asset_slot_resolve_intents, asset_slot_resolve_intents_defaulting, assign_resource_contrib,
    build_control_place_rewrite, can_pay_among, candidates_at_actor_location,
    check_initiation_validity, chuck_boost_path, chuck_cheap_path, chuck_fast_path, chuck_grants,
    compose_play_paths, confirm_path_choice, confirm_pay_contrib_choice,
    default_asset_control_place, default_path_choice, default_play_path, default_resource_contrib,
    dual_draw_intents, effective_resource_cost, evaluate_path, filter_valid_play_paths,
    fold_effective_resource_cost, immediate_play_path, is_would_rewrite,
    offer_asset_control_place, offer_asset_slot_discard, offer_chuck_play_paths,
    offer_other_hand_pay_contrib, offer_path_choice, offer_pay_contrib_choice, offer_play_paths,
    other_hand_path_and_ctx, other_hand_place_rewrite, other_hand_resolve_spec,
    pack_enter_with_discards, path_from_grant, payer_roster, place_destination_region,
    play_effect_intents, play_event_body_eff, play_framework_finalize_intents,
    play_resolve_intents, preview_enter_board, query_resource_cost, query_skill_test_value,
    query_typed_skill, resolve_asset_control_place, resolve_path_choice,
    resolve_pay_contrib_choice, resource_pay_intents, restriction_allows_play,
    resolve_would_create, run_initiation, run_other_hand_play, run_owe_me_inner_play,
    settle_resource_contrib, skill_mod_policies, supports_control_place_rewrite, top_of_deck,
    AdditionalCost, AlternatePlayGrant, AssetControlPlaceCandidate, AssetControlPlaceError,
    AssetControlPlaceRequest, AssetSlotResolve, GrantMode, InitiationKind, InitiationPath,
    InitiationReport, OtherHandControl, OtherHandError, OtherHandPlaySpec, PathChoiceError,
    PathChoiceRequest, PathError, PathEvalContext, PathEvaluation, PathMenuItem, PathOffer,
    PayContribChoiceRequest, PayContribError, PlayForm, PlayPathTransform, PlayResolveSpec,
    SkillModKind, SkillModScope, SkillModifier, TypedSkill, ValidityError, WindowConstraint,
    STAT_RESOURCE_COST, STAT_SKILL_VALUE,
};
pub use black_market::{
    finalize_empty_cohort, may_play_via_black_market, open_black_market, play_source_grant,
    playable_card_ids, shuffle_still_set_aside, BlackMarketError, GcReport, OpenReport, OpenSpec,
    OwnerDeckMap, ShuffleReport, PLACE_BLACK_MARKET,
};
pub use intent::{
    commit, dry_run, engagement_relation, gained, guard_policy, leave_enter_views_of_swap,
    CommitError, CommitReport, Intent, PlaceTimingView,
};
pub use legal::{fold_guards, legal, play_source_region_ids, GuardedAct, LegalVerdict};
pub use encounter::{
    draw_encounter, resolve_card, resolve_drawn_encounter_card, spawn_from_encounter_draw,
    EncounterCardFlags, EncounterCardReport, EncounterDrawReport, EncounterDrawSpec,
    EncounterError, ResolveCardSpec, TIMING_AFTER_ENCOUNTER_CARD as ENC_AFTER_CARD,
    TIMING_ENCOUNTER_CARD_DRAWN,
};
pub use mount::{
    after_location_move, after_location_move_with_clues, card_limbo_region,
    effect_move_then_mounts, finalize_limbo_discard_intents, fire, fire_after_card_settle,
    fire_after_enemy_attack, fire_after_was_attacked, fire_enemy_3_2, fire_on_defeat,
    fire_post_st7_fail, infer_limbo_discard_region, mount_keyword_alert, mount_keyword_doomed,
    mount_keyword_elusive, mount_keyword_hunter, mount_keyword_patrol, mount_keyword_retaliate,
    mount_keyword_surge, mount_rules_builtins, FireContext, FireReport, Mount, MountBody,
    MountError, MountSource, MountTable, MOUNT_LIMBO_CLEANUP, TIMING_AFTER_CARD_SETTLE,
    TIMING_AFTER_ENCOUNTER_CARD, TIMING_AFTER_ENEMY_ATTACK, TIMING_AFTER_WAS_ATTACKED,
    TIMING_COLOCATION, TIMING_ENEMY_3_2, TIMING_ON_DEFEAT, TIMING_POST_ST7_FAIL,
};
pub use query::{
    fold_stat_policy, fold_stats, fold_stats_for_subject, query_stat, query_stat_for_subject,
};
pub use priority::{
    after_settle as after_settle_priority, enqueue_encounter_draw_framework,
    encounter as encounter_priority, mount_band, PriorityQueue,
};
pub use seq::{
    insert_flow, RunOpts, SeqError, SeqFrame, SeqRuntime, SeqStack, TimingBus, TimingEvent,
    TimingSlot, Trigger,
};
pub use skill_test::{
    begin as skill_test_begin, close_player_window as skill_test_close_player_window,
    enqueue_st7 as skill_test_enqueue_st7,
    enqueue_st7_with_body as skill_test_enqueue_st7_with_body,
    pending_player_window as skill_test_pending_player_window, pop_ended as skill_test_pop_ended,
    run_linear as skill_test_run_linear, run_linear_in_seq as skill_test_run_linear_in_seq,
    step as skill_test_step, waiting_player_window as skill_test_waiting_player_window,
    SkillTestError, SkillTestRequest, St7FireBody, StStep, PW_SKILL_TEST_AFTER_COMMIT,
    PW_SKILL_TEST_AFTER_REVEAL, SKILL_TEST_FLOW, SKILL_VALUE_STAT,
};
pub use slot::{
    all_exact_covers, board_after_discard, build_board_from_snapshot,
    build_board_from_snapshot_with_blanks, build_pool, can_confirm, can_select_more,
    clears_overflow, exact_cover, first_exact_cover, grants_revoked_by, is_assignable,
    is_kind_assignable, is_overflow, offer_slot_discard_choice, overflowing_kinds,
    query_slot_need, relevant_kinds, resolve_slot_discard_choice, slot_need_stat,
    unrestricted_kind_pressure, validate_discard_selection, with_entering, AssignCtx, SeatFilter,
    SlotBoard, SlotDiscardChoiceRequest, SlotGrantSpec, SlotKind, SlotOccupier, SlotSeat,
    SlotSelectionError,
};
pub use rng::{RngMode, RngState};
pub use world::{
    AssignConstraintBody, Audience, Board, Card, CardType, Chronicle, Constraints, Data,
    DirectivePayload, Face, Facts, Feasibility, Focus, Framework, FrameworkCursor, GatePayload,
    GateScope, GainedCharacteristic, GuardPolarity, InfoShell, LimboKind, LimitStore,
    ListenerPayload, LogEntry, ModifierPayload, Policy, PolicyBody, PolicyKind, Region,
    RegionShape, Relation, RelationBody, Run, Seat, Snapshot, Subject, TOKEN_SUPPLY,
};
pub use restriction::{
    after_unique_enter_collision_listener_hook, blocks_unique_enter_play, commit_hidden_enter_hand,
    enter_play_with_unique_displace, expand_restriction_keywords, forbids_attack_target,
    forbids_leave_hand, forbids_leave_play, diverts_hidden_encounter,
    diverts_unique_title_conflict, hidden_ability_legal_for_bearer, is_aloof,
    is_unique_encounter_side, is_unique_player_side, listens_unique_enter_collision,
    mount_hidden_keyword, mount_permanent_keyword, mount_unique_collision_listener,
    mount_unique_keyword, player_discard_region_id, register_aloof, register_hidden,
    register_permanent, register_unique, resolve_unique_permanent_setup, unique_copy_in_play,
    unique_player_copy_in_play, unique_title_collision_discard_intents, unregister_hidden,
    RestrictionError, UniqueDisplaceReport, UniquePermanentOffer, UniquePermanentSetupReport,
    COMPOSITION_UNIQUE_TITLE_COLLISION, PLACE_SET_ASIDE, PLACE_UNIQUE_OVERFLOW, TIMING_ENTER_PLAY,
};
pub use zone::{
    leave_destination, leave_play_cleanup_intents, leave_play_routed, place_is_in_play,
    while_in_play_expire_intents, zone_move, zone_move_with_unique_listeners, LeaveDestKind,
    LeaveRoutes, ZoneError, ZoneMoveReport,
};
