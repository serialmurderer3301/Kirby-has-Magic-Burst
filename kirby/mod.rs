use smash::app::sv_animcmd::*;
use smash::phx::Hash40;
use smash::app::lua_bind::*;
use smash::lib::lua_const::*;
use smash::app::utility::get_kind;
use smash::hash40;
use smash::lua2cpp::*;
use smashline::*;
use smash_script::*;
use smash::lib::{L2CValue, L2CAgent};
use std::mem;
use smash::app::*;
use smash::phx::Vector3f;
use super::*;

unsafe extern "C" fn game_bravespecialnhold(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 6.0);
    if macros::is_excute(agent) {
        ArticleModule::generate_article(agent.module_accessor, *FIGHTER_BRAVE_GENERATE_ARTICLE_CRASH, false, -1);
    }
    frame(agent.lua_state_agent, 16.0);
    macros::FT_MOTION_RATE(agent, 0.7);
    frame(agent.lua_state_agent, 53.0);
    macros::FT_MOTION_RATE(agent, 1.0);
    let boma = smash::app::sv_system::battle_object_module_accessor(agent.lua_state_agent); 
    let situation_kind = StatusModule::situation_kind(boma);
    let is_ground = situation_kind == *SITUATION_KIND_GROUND;
    if is_ground{
        StatusModule::change_status_request_from_script(agent.module_accessor, *FIGHTER_STATUS_KIND_WAIT, true); 
    }else {
        StatusModule::change_status_request_from_script(agent.module_accessor, *FIGHTER_STATUS_KIND_FALL, true); 
    }
}

unsafe extern "C" fn effect_bravespecialnhold(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::LANDING_EFFECT(agent, Hash40::new("sys_atk_smoke"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 0.7, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn sound_bravespecialnhold(agent: &mut L2CAgentBase) {
    macros::PLAY_SE(agent, Hash40::new("vc_kirby_copy_brave_rnd_special_n02_jp"));
}

unsafe extern "C" fn expression_bravespecialnhold(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        slope!(agent, *MA_MSC_CMD_SLOPE_SLOPE, *SLOPE_STATUS_LR);
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
    }
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_nohitm"), 0, false, *BATTLE_OBJECT_ID_INVALID as u32);
    }
}
//status
unsafe extern "C" fn kirby_brave_specialn_main(agent: &mut L2CWeaponCommon) -> L2CValue {
    MotionModule::change_motion(agent.module_accessor, Hash40::new("brave_special_n_hold"), 0.0, 1.0, false, 0.0, false, false);
    agent.fastshift(L2CValue::Ptr(kirby_brave_specialn_main_loop as *const () as _))
}
unsafe extern "C" fn kirby_brave_specialn_main_loop(agent: &mut L2CWeaponCommon) -> L2CValue {
    return 0.into();
}


pub fn install() {
	Agent::new("kirby")
    .acmd("game_bravespecialnhold", game_bravespecialnhold, Priority::Low)
    .acmd("effect_bravespecialnhold", effect_bravespecialnhold, Priority::Low)
    .acmd("sound_bravespecialnhold", sound_bravespecialnhold, Priority::Low)    
    .acmd("expression_bravespecialnhold", expression_bravespecialnhold, Priority::Low)
    .status(Main, *FIGHTER_KIRBY_STATUS_KIND_BRAVE_SPECIAL_N, kirby_brave_specialn_main)
    .install();
}