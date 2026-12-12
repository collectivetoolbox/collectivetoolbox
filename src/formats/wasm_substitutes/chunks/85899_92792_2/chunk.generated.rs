// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Generated native Rust WebAssembly substitute chunk `85899_92792_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_a9c241bca131(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i64 = 0i64;
    let mut l251: i64 = 0i64;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i64 = 0i64;
    let mut l277: i64 = 0i64;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
    l5 = s_i32_0;
    l6 = l3;
    l7 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l9 = l3;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l9)?;
            ops::i32_store8(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 12u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
    l16 = s_i64_0;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l16, l17, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l18 = l3;
            l19 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l18)?;
            ops::i32_store8(vm, 0, l24, 4u32, l19)?;
            ops::i32_store(vm, 0, l24, 8u32, l21)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 8i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 8i64, host)?;
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    l28 = l29;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    l30 = l31;
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l34 = s_i32_0;
    l35 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l35, l34) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
            l36 = s_i32_0;
            'blk_5: {
                l37 = l3;
                l38 = 1i32;
                l39 = 1114758i64;
                l40 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                l41 = s_i32_0;
                ops::i64_store(vm, 0, l41, 0u32, l39)?;
                ops::i64_store(vm, 0, l41, 8u32, l40)?;
                l42 = l41;
                l43 = 0i32;
                l44 = 1114112i64;
                l45 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                l46 = s_i32_0;
                ops::i64_store(vm, 0, l46, 0u32, l44)?;
                ops::i64_store(vm, 0, l46, 8u32, l45)?;
                l47 = l46;
                l48 = 1i32;
                l49 = l36;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l49, host)?;
                l50 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l37, l38, l42, l43, l47, l48, l50, host)?;
                l51 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l52 = l3;
                        l53 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l54 = s_i32_0;
                        ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                        ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                        l55 = l54;
                        s_i32_0 = ops::i32_load(vm, 0, l51, 12u32)?;
                        l56 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l57 = s_i32_0;
                        ops::i32_store(vm, 0, l57, 0u32, l52)?;
                        ops::i32_store8(vm, 0, l57, 4u32, l53)?;
                        ops::i32_store(vm, 0, l57, 8u32, l55)?;
                        ops::i32_store(vm, 0, l57, 12u32, l56)?;
                        l58 = l57;
                        return Ok(l58);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                l59 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                l60 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                l61 = s_i32_0;
                l62 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l62, l61) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l60, ops::i32_mul(l62, 4i32)), 0u32)?;
                        l63 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
                            l64 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l64, host)?;
                            l65 = s_i32_0;
                            l66 = l65;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l66, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            l67 = l3;
                            l68 = l65;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l67, l68, host)?;
                            l69 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
                            l70 = s_i32_0;
                            l71 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l70, l71, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l72 = l3;
                                    l73 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l74 = s_i32_0;
                                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                    l75 = l74;
                                    s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                                    l76 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l77 = s_i32_0;
                                    ops::i32_store(vm, 0, l77, 0u32, l72)?;
                                    ops::i32_store8(vm, 0, l77, 4u32, l73)?;
                                    ops::i32_store(vm, 0, l77, 8u32, l75)?;
                                    ops::i32_store(vm, 0, l77, 12u32, l76)?;
                                    l78 = l77;
                                    return Ok(l78);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
                            l79 = s_i32_0;
                            l80 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l79, l80, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
                            l81 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l81, host)?;
                            l82 = s_i64_0;
                            l83 = 3i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l82, l83, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l84 = l81;
                                    l85 = 0i64;
                                    l86 = 1114112i64;
                                    l87 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                                    l89 = l88;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l84, l85, l89, host)?;
                                    l90 = s_i32_0;
                                    l91 = 1114696i64;
                                    l92 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i64_store(vm, 0, l93, 0u32, l91)?;
                                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                                    l94 = l93;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l90, l94, host)?;
                                    'blk_14: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l95 = l81;
                                            l96 = 2i64;
                                            l97 = 1114112i64;
                                            l98 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l99 = s_i32_0;
                                            ops::i64_store(vm, 0, l99, 0u32, l97)?;
                                            ops::i64_store(vm, 0, l99, 8u32, l98)?;
                                            l100 = l99;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l95, l96, l100, host)?;
                                            l101 = s_i32_0;
                                            l102 = 1114686i64;
                                            l103 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l104 = s_i32_0;
                                            ops::i64_store(vm, 0, l104, 0u32, l102)?;
                                            ops::i64_store(vm, 0, l104, 8u32, l103)?;
                                            l105 = l104;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l101, l105, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        }
                                    }
                                }
                            }
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            l106 = l81;
                            l107 = 1i64;
                            l108 = 1114112i64;
                            l109 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i64_store(vm, 0, l110, 0u32, l108)?;
                            ops::i64_store(vm, 0, l110, 8u32, l109)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 16usize, l106, l107, l111, host)?;
                            l112 = s_i32_0;
                            l113 = l112;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l113, host)?;
                            l114 = s_i32_0;
                            l115 = l3;
                            l116 = l112;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l115, l116, host)?;
                            l117 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l117, 4u32)?;
                            l118 = s_i32_0;
                            l119 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l118, l119, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l120 = l3;
                                    l121 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    vm.deduct_1(host)?;
                                    l122 = s_i32_0;
                                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                                    ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                                    l123 = l122;
                                    s_i32_0 = ops::i32_load(vm, 0, l117, 8u32)?;
                                    l124 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l125 = s_i32_0;
                                    ops::i32_store(vm, 0, l125, 0u32, l120)?;
                                    ops::i32_store8(vm, 0, l125, 4u32, l121)?;
                                    ops::i32_store(vm, 0, l125, 8u32, l123)?;
                                    ops::i32_store(vm, 0, l125, 12u32, l124)?;
                                    l126 = l125;
                                    return Ok(l126);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l117, 4u32)?;
                            l127 = s_i32_0;
                            l128 = 1i32;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l127, l128, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            l129 = l112;
                            l130 = l114;
                            s_i32_0 = ops::i32_load(vm, 0, l117, 8u32)?;
                            l131 = s_i32_0;
                            l132 = 0i32;
                            l133 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l129, l130, l131, l132, l133, host)?;
                            l134 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l134, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l134, 4u32)?;
                                    l135 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l135, 0u32)?;
                                    l136 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
                                    l137 = s_i32_0;
                                    l138 = 0i32;
                                    'blk_19: {
                                        'blk_20: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l138, l137) != 0 {
                                                break 'blk_19;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l136, ops::i32_mul(l138, 4i32)), 0u32)?;
                                            l139 = s_i32_0;
                                            'blk_21: {
                                                l140 = l28;
                                                s_i32_0 = ops::i32_load(vm, 0, l139, 4u32)?;
                                                l141 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l140, l141, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                'blk_22: {
                                                    if s_i32_0 != 0 {
                                                        l142 = l28;
                                                        s_i32_0 = ops::i32_load(vm, 0, l139, 4u32)?;
                                                        l143 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l142, l143, host)?;
                                                        l28 = s_i32_0;
                                                        l144 = l26;
                                                        l145 = l139;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l144, l145, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l138 = ops::i32_add(l138, 1i32);
                                            continue 'blk_20;
                                            break 'blk_20;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_23: {
                                if l2 != 0 {
                                    l146 = l112;
                                    l147 = l114;
                                    s_i32_0 = ops::i32_load(vm, 0, l117, 8u32)?;
                                    l148 = s_i32_0;
                                    l149 = 1i32;
                                    l150 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l146, l147, l148, l149, l150, host)?;
                                    l151 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l151, 0u32)?;
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l151, 4u32)?;
                                            l152 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
                                            l153 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l152, 4u32)?;
                                            l154 = s_i32_0;
                                            l155 = 0i32;
                                            'blk_25: {
                                                'blk_26: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l155, l154) != 0 {
                                                        break 'blk_25;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l153, ops::i32_mul(l155, 4i32)), 0u32)?;
                                                    l156 = s_i32_0;
                                                    'blk_27: {
                                                        l157 = l30;
                                                        s_i32_0 = ops::i32_load(vm, 0, l156, 4u32)?;
                                                        l158 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l157, l158, host)?;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                        'blk_28: {
                                                            if s_i32_0 != 0 {
                                                                l159 = l30;
                                                                s_i32_0 = ops::i32_load(vm, 0, l156, 4u32)?;
                                                                l160 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l159, l160, host)?;
                                                                l30 = s_i32_0;
                                                                l161 = l27;
                                                                l162 = l156;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l161, l162, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l155 = ops::i32_add(l155, 1i32);
                                                    continue 'blk_26;
                                                    break 'blk_26;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l62 = ops::i32_add(l62, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l35 = ops::i32_add(l35, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 2i64, host)?;
    l163 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l26, host)?;
    l164 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l164, host)?;
    l165 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l165, host)?;
    l166 = s_i64_0;
    l167 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 25usize, l166, l167, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
            l168 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 128i64, host)?;
            l169 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
            l170 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
            l171 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l173 = s_i32_0;
            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
            ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
            l172 = l173;
            l174 = 0i32;
            l175 = l165;
            s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
            l176 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
            l177 = s_i32_0;
            l178 = 0i32;
            vm.deduct_1(host)?;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l178, l177) != 0 {
                        break 'blk_30;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l176, ops::i32_mul(l178, 4i32)), 0u32)?;
                    l179 = s_i32_0;
                    'blk_32: {
                        s_i32_0 = ops::i32_load(vm, 0, l179, 12u32)?;
                        l180 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l180, 0u32)?;
                        l181 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l180, 4u32)?;
                        l182 = s_i32_0;
                        l183 = 0i32;
                        'blk_33: {
                            'blk_34: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l183, l182) != 0 {
                                    break 'blk_33;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l181, ops::i32_mul(l183, 4i32)), 0u32)?;
                                l184 = s_i32_0;
                                'blk_35: {
                                    l185 = l172;
                                    l186 = l184;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l185, l186, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    'blk_36: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l172, host)?;
                                            l188 = s_i64_0;
                                            l189 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 27usize, l188, l189, host)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                            l187 = s_i32_0;
                                            l190 = l187;
                                            l191 = l172;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l190, l191, host)?;
                                            l192 = l187;
                                            l193 = l184;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l192, l193, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l187, host)?;
                                            l172 = s_i32_0;
                                        } else {
                                        }
                                    }
                                }
                                l183 = ops::i32_add(l183, 1i32);
                                continue 'blk_34;
                                break 'blk_34;
                            }
                        }
                        l194 = l168;
                        s_i32_0 = ops::i32_load(vm, 0, l179, 16u32)?;
                        l195 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l194, l195, host)?;
                        l196 = l169;
                        s_i32_0 = ops::i32_load(vm, 0, l179, 28u32)?;
                        l197 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l196, l197, host)?;
                        l198 = l170;
                        s_i32_0 = ops::i32_load(vm, 0, l179, 20u32)?;
                        l199 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l198, l199, host)?;
                        l200 = l171;
                        s_i32_0 = ops::i32_load(vm, 0, l179, 24u32)?;
                        l201 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l200, l201, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l179, 10u32)?;
                        'blk_37: {
                            if s_i32_0 != 0 {
                                l174 = 1i32;
                            } else {
                            }
                        }
                    }
                    l178 = ops::i32_add(l178, 1i32);
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            l202 = 0i32;
            l203 = 1i32;
            l204 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l168, host)?;
            l205 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 29usize, l205, host)?;
            l206 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l169, host)?;
            l207 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 30usize, l202, l203, l204, l206, l207, host)?;
            l208 = s_i32_0;
            l209 = l163;
            l210 = 0i32;
            l211 = 0i32;
            l212 = 1i32;
            l213 = l174;
            l214 = 0i64;
            l215 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l216 = s_i32_0;
            ops::i64_store(vm, 0, l216, 0u32, l214)?;
            ops::i64_store(vm, 0, l216, 8u32, l215)?;
            l217 = l216;
            l218 = l5;
            l219 = l1;
            l220 = l172;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l170, host)?;
            l221 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l171, host)?;
            l222 = s_i32_0;
            l223 = l208;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l224 = s_i32_0;
            ops::i32_store8(vm, 0, l224, 0u32, l210)?;
            ops::i32_store8(vm, 0, l224, 1u32, l211)?;
            ops::i32_store8(vm, 0, l224, 2u32, l212)?;
            ops::i32_store8(vm, 0, l224, 3u32, l213)?;
            ops::i32_store(vm, 0, l224, 4u32, l217)?;
            ops::i32_store(vm, 0, l224, 8u32, l218)?;
            ops::i32_store(vm, 0, l224, 12u32, l219)?;
            ops::i32_store(vm, 0, l224, 16u32, l220)?;
            ops::i32_store(vm, 0, l224, 20u32, l221)?;
            ops::i32_store(vm, 0, l224, 24u32, l222)?;
            ops::i32_store(vm, 0, l224, 28u32, l223)?;
            l225 = l224;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l209, l225, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l27, host)?;
    l226 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l226, host)?;
    l227 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l227, host)?;
    l228 = s_i64_0;
    l229 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 25usize, l228, l229, host)?;
    'blk_38: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
            l230 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 128i64, host)?;
            l231 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
            l232 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
            l233 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l235 = s_i32_0;
            ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
            ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
            l234 = l235;
            l236 = 0i32;
            l237 = l227;
            s_i32_0 = ops::i32_load(vm, 0, l237, 0u32)?;
            l238 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l237, 4u32)?;
            l239 = s_i32_0;
            l240 = 0i32;
            'blk_39: {
                'blk_40: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l240, l239) != 0 {
                        break 'blk_39;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l238, ops::i32_mul(l240, 4i32)), 0u32)?;
                    l241 = s_i32_0;
                    'blk_41: {
                        s_i32_0 = ops::i32_load(vm, 0, l241, 12u32)?;
                        l242 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l242, 0u32)?;
                        l243 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l242, 4u32)?;
                        l244 = s_i32_0;
                        l245 = 0i32;
                        'blk_42: {
                            'blk_43: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l245, l244) != 0 {
                                    break 'blk_42;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l243, ops::i32_mul(l245, 4i32)), 0u32)?;
                                l246 = s_i32_0;
                                'blk_44: {
                                    l247 = l234;
                                    l248 = l246;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l247, l248, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    'blk_45: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l234, host)?;
                                            l250 = s_i64_0;
                                            l251 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 27usize, l250, l251, host)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                            l249 = s_i32_0;
                                            l252 = l249;
                                            l253 = l234;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l252, l253, host)?;
                                            l254 = l249;
                                            l255 = l246;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l254, l255, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l249, host)?;
                                            l234 = s_i32_0;
                                        } else {
                                        }
                                    }
                                }
                                l245 = ops::i32_add(l245, 1i32);
                                continue 'blk_43;
                                break 'blk_43;
                            }
                        }
                        l256 = l230;
                        s_i32_0 = ops::i32_load(vm, 0, l241, 16u32)?;
                        l257 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l256, l257, host)?;
                        l258 = l231;
                        s_i32_0 = ops::i32_load(vm, 0, l241, 28u32)?;
                        l259 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l258, l259, host)?;
                        l260 = l232;
                        s_i32_0 = ops::i32_load(vm, 0, l241, 20u32)?;
                        l261 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l260, l261, host)?;
                        l262 = l233;
                        s_i32_0 = ops::i32_load(vm, 0, l241, 24u32)?;
                        l263 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 28usize, l262, l263, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l241, 10u32)?;
                        'blk_46: {
                            if s_i32_0 != 0 {
                                l236 = 1i32;
                            } else {
                            }
                        }
                    }
                    l240 = ops::i32_add(l240, 1i32);
                    continue 'blk_40;
                    break 'blk_40;
                }
            }
            l264 = 1i32;
            l265 = 1i32;
            l266 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l230, host)?;
            l267 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 29usize, l267, host)?;
            l268 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l231, host)?;
            l269 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 30usize, l264, l265, l266, l268, l269, host)?;
            l270 = s_i32_0;
            l271 = l163;
            l272 = 1i32;
            l273 = 0i32;
            l274 = 1i32;
            l275 = l236;
            l276 = 0i64;
            l277 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l278 = s_i32_0;
            ops::i64_store(vm, 0, l278, 0u32, l276)?;
            ops::i64_store(vm, 0, l278, 8u32, l277)?;
            l279 = l278;
            l280 = l5;
            l281 = l1;
            l282 = l234;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l232, host)?;
            l283 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l233, host)?;
            l284 = s_i32_0;
            l285 = l270;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l286 = s_i32_0;
            ops::i32_store8(vm, 0, l286, 0u32, l272)?;
            ops::i32_store8(vm, 0, l286, 1u32, l273)?;
            ops::i32_store8(vm, 0, l286, 2u32, l274)?;
            ops::i32_store8(vm, 0, l286, 3u32, l275)?;
            ops::i32_store(vm, 0, l286, 4u32, l279)?;
            ops::i32_store(vm, 0, l286, 8u32, l280)?;
            ops::i32_store(vm, 0, l286, 12u32, l281)?;
            ops::i32_store(vm, 0, l286, 16u32, l282)?;
            ops::i32_store(vm, 0, l286, 20u32, l283)?;
            ops::i32_store(vm, 0, l286, 24u32, l284)?;
            ops::i32_store(vm, 0, l286, 28u32, l285)?;
            l287 = l286;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l271, l287, host)?;
        } else {
        }
    }
    l288 = l3;
    l289 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, l163, host)?;
    l290 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l291 = s_i32_0;
    ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
    ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
    l292 = l291;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l293 = s_i32_0;
    ops::i32_store(vm, 0, l293, 0u32, l288)?;
    ops::i32_store8(vm, 0, l293, 4u32, l289)?;
    ops::i32_store(vm, 0, l293, 8u32, l290)?;
    ops::i32_store(vm, 0, l293, 12u32, l292)?;
    l294 = l293;
    return Ok(l294);
    }

    #[inline(never)]
    pub fn f_13719e3ad324(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l2;
    l4 = l1;
    l5 = 1114686i64;
    l6 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l10 = l2;
            l11 = 0i32;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l10)?;
            ops::i32_store8(vm, 0, l16, 4u32, l11)?;
            ops::i32_store8(vm, 0, l16, 5u32, l12)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_4: {
                l23 = l2;
                l24 = 1i32;
                l25 = 1114758i64;
                l26 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l27 = s_i32_0;
                ops::i64_store(vm, 0, l27, 0u32, l25)?;
                ops::i64_store(vm, 0, l27, 8u32, l26)?;
                l28 = l27;
                l29 = 1i32;
                s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                l30 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l30, host)?;
                l31 = s_i32_0;
                l32 = 0i32;
                l33 = 1114112i64;
                l34 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l35 = s_i32_0;
                ops::i64_store(vm, 0, l35, 0u32, l33)?;
                ops::i64_store(vm, 0, l35, 8u32, l34)?;
                l36 = l35;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l23, l24, l28, l29, l31, l32, l36, host)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l38 = l2;
                        l39 = 0i32;
                        l40 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l41 = s_i32_0;
                        ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                        ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                        l42 = l41;
                        s_i32_0 = ops::i32_load(vm, 0, l37, 12u32)?;
                        l43 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l44 = s_i32_0;
                        ops::i32_store(vm, 0, l44, 0u32, l38)?;
                        ops::i32_store8(vm, 0, l44, 4u32, l39)?;
                        ops::i32_store8(vm, 0, l44, 5u32, l40)?;
                        ops::i32_store(vm, 0, l44, 8u32, l42)?;
                        ops::i32_store(vm, 0, l44, 12u32, l43)?;
                        l45 = l44;
                        return Ok(l45);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                l46 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                l47 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                l48 = s_i32_0;
                l49 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l49, l48) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l47, ops::i32_mul(l49, 4i32)), 0u32)?;
                        l50 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l51, host)?;
                            l52 = s_i32_0;
                            l53 = l52;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l53, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l54 = l2;
                                    l55 = l52;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l54, l55, host)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                                    l2 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 4u32)?;
                                    l57 = s_i32_0;
                                    l58 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l57, l58, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l59 = l2;
                                            l60 = 0i32;
                                            l61 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l62 = s_i32_0;
                                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                                            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                                            l63 = l62;
                                            s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
                                            l64 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l65 = s_i32_0;
                                            ops::i32_store(vm, 0, l65, 0u32, l59)?;
                                            ops::i32_store8(vm, 0, l65, 4u32, l60)?;
                                            ops::i32_store8(vm, 0, l65, 5u32, l61)?;
                                            ops::i32_store(vm, 0, l65, 8u32, l63)?;
                                            ops::i32_store(vm, 0, l65, 12u32, l64)?;
                                            l66 = l65;
                                            return Ok(l66);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 4u32)?;
                                    l67 = s_i32_0;
                                    l68 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l67, l68, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
                                            l69 = s_i32_0;
                                            l70 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l69, l70, host)?;
                                            l71 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l71, 8u32)?;
                                                    l72 = s_i64_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, s_i32_0, host)?;
                                                    l73 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l72, l73, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l74 = l2;
                                                    l75 = 1i32;
                                                    l76 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                                                    l77 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l78 = s_i32_0;
                                                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                                    l79 = l78;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l80 = s_i32_0;
                                                    ops::i32_store(vm, 0, l80, 0u32, l74)?;
                                                    ops::i32_store8(vm, 0, l80, 4u32, l75)?;
                                                    ops::i32_store8(vm, 0, l80, 5u32, l76)?;
                                                    ops::i32_store(vm, 0, l80, 8u32, l77)?;
                                                    ops::i32_store(vm, 0, l80, 12u32, l79)?;
                                                    l81 = l80;
                                                    return Ok(l81);
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l49 = ops::i32_add(l49, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l82 = l2;
    l83 = 1i32;
    l84 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l85 = s_i32_0;
    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
    l86 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l87 = s_i32_0;
    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
    l88 = l87;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i32_store(vm, 0, l89, 0u32, l82)?;
    ops::i32_store8(vm, 0, l89, 4u32, l83)?;
    ops::i32_store8(vm, 0, l89, 5u32, l84)?;
    ops::i32_store(vm, 0, l89, 8u32, l86)?;
    ops::i32_store(vm, 0, l89, 12u32, l88)?;
    l90 = l89;
    return Ok(l90);
    }

    #[inline(never)]
    pub fn f_f2f8239a0335(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l6, 16u32, 48i32)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    l8 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 40i64, host)?;
    l9 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l10 = l8;
            l11 = 0i64;
            l12 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l14, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l15 = l8;
            l16 = 10i64;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                    l21 = s_i32_0;
                    s_i32_0 = l21;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 8u32)?;
                    l22 = s_i32_0;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i32_0 = l25;
                }
            }
            l26 = s_i32_0;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 1u32)?;
                    l29 = s_i32_0;
                    l30 = 48i32;
                    l31 = l29;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l30, l31, host)?;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 2u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = 48i32;
                }
            }
            l33 = s_i32_0;
            l34 = l9;
            l35 = l33;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l34, l35, host)?;
            l36 = l8;
            l37 = 10i64;
            l38 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l36, l40, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = l42;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 8u32)?;
                    l43 = s_i32_0;
                    l44 = 0i64;
                    l45 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    s_i32_0 = l46;
                }
            }
            l8 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
    l47 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l47, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l48 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l47, host)?;
    l49 = s_i64_0;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            l50 = l49;
            l51 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l50, l51, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_7;
            }
            l52 = l49;
            l53 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l52, l53, host)?;
            l49 = s_i64_0;
            l54 = l48;
            l55 = l47;
            l56 = l49;
            l57 = 48i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l55, l56, l57, host)?;
            l58 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l54, l58, host)?;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l48, host)?;
    l59 = s_i32_0;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_23f95d7e0f1b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 3342336i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 24i64, host)?;
            l8 = s_i32_0;
            l9 = l8;
            l10 = 108i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l9, l10, host)?;
            l11 = l8;
            l12 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
            l13 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l11, l13, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l8, host)?;
            l14 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    l15 = l2;
    l16 = 2228224i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, l19, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 10i64, host)?;
            l20 = s_i32_0;
            l21 = l20;
            l22 = 102i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l21, l22, host)?;
            l23 = l20;
            l24 = l2;
            l25 = 2228224i64;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l24, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l29, host)?;
            l30 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l23, l30, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
            l31 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
        } else {
        }
    }
    l32 = l2;
    l33 = 1114112i64;
    l34 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l32, l36, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l37 = l2;
            l38 = 1114112i64;
            l39 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l37, l41, host)?;
            l42 = s_i32_0;
            let __t0 = l42;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 12i64, host)?;
    l43 = s_i32_0;
    l44 = l43;
    l45 = 117i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l44, l45, host)?;
    l46 = l43;
    l47 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l47, host)?;
    l48 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l46, l48, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l43, host)?;
    l49 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l49));
    }

    #[inline(never)]
    pub fn f_23f95d7e0f1b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_23f95d7e0f1b_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5e396f012a36_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l2 = s_i32_0;
    l3 = l1;
    let __t0 = l2;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_5e396f012a36(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5e396f012a36_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_47e8f386a66b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i64 = 0i64;
    let mut l191: i64 = 0i64;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i64 = 0i64;
    let mut l278: i64 = 0i64;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i64 = 0i64;
    let mut l299: i64 = 0i64;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i64 = 0i64;
    let mut l306: i64 = 0i64;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i64 = 0i64;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i64 = 0i64;
    let mut l329: i32 = 0i32;
    let mut l330: i64 = 0i64;
    let mut l331: i64 = 0i64;
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i64 = 0i64;
    let mut l335: i64 = 0i64;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i64 = 0i64;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i64 = 0i64;
    let mut l348: i64 = 0i64;
    let mut l349: i64 = 0i64;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i64 = 0i64;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i64 = 0i64;
    let mut l361: i64 = 0i64;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i64 = 0i64;
    let mut l384: i64 = 0i64;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i64 = 0i64;
    let mut l389: i64 = 0i64;
    let mut l390: i32 = 0i32;
    let mut l391: i64 = 0i64;
    let mut l392: i64 = 0i64;
    let mut l393: i64 = 0i64;
    let mut l394: i64 = 0i64;
    let mut l395: i64 = 0i64;
    let mut l396: i64 = 0i64;
    let mut l397: i64 = 0i64;
    let mut l398: i64 = 0i64;
    let mut l399: i32 = 0i32;
    let mut l400: i32 = 0i32;
    let mut l401: i64 = 0i64;
    let mut l402: i32 = 0i32;
    let mut l403: i32 = 0i32;
    let mut l404: i32 = 0i32;
    let mut l405: i32 = 0i32;
    let mut l406: i32 = 0i32;
    let mut l407: i32 = 0i32;
    let mut l408: i32 = 0i32;
    let mut l409: i32 = 0i32;
    let mut l410: i64 = 0i64;
    let mut l411: i64 = 0i64;
    let mut l412: i64 = 0i64;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i64 = 0i64;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i64 = 0i64;
    let mut l424: i64 = 0i64;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i32 = 0i32;
    let mut l429: i32 = 0i32;
    let mut l430: i32 = 0i32;
    let mut l431: i32 = 0i32;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i32 = 0i32;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i32 = 0i32;
    let mut l438: i32 = 0i32;
    let mut l439: i32 = 0i32;
    let mut l440: i32 = 0i32;
    let mut l441: i32 = 0i32;
    let mut l442: i32 = 0i32;
    let mut l443: i32 = 0i32;
    let mut l444: i32 = 0i32;
    let mut l445: i32 = 0i32;
    let mut l446: i32 = 0i32;
    let mut l447: i64 = 0i64;
    let mut l448: i64 = 0i64;
    let mut l449: i64 = 0i64;
    let mut l450: i64 = 0i64;
    let mut l451: i32 = 0i32;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i32 = 0i32;
    let mut l457: i32 = 0i32;
    let mut l458: i64 = 0i64;
    let mut l459: i64 = 0i64;
    let mut l460: i64 = 0i64;
    let mut l461: i64 = 0i64;
    let mut l462: i64 = 0i64;
    let mut l463: i64 = 0i64;
    let mut l464: i64 = 0i64;
    let mut l465: i64 = 0i64;
    let mut l466: i64 = 0i64;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i64 = 0i64;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i32 = 0i32;
    let mut l477: i64 = 0i64;
    let mut l478: i64 = 0i64;
    let mut l479: i32 = 0i32;
    let mut l480: i32 = 0i32;
    let mut l481: i32 = 0i32;
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i32 = 0i32;
    let mut l494: i32 = 0i32;
    let mut l495: i32 = 0i32;
    let mut l496: i32 = 0i32;
    let mut l497: i32 = 0i32;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i32 = 0i32;
    let mut l501: i32 = 0i32;
    let mut l502: i32 = 0i32;
    let mut l503: i32 = 0i32;
    let mut l504: i32 = 0i32;
    let mut l505: i32 = 0i32;
    let mut l506: i32 = 0i32;
    let mut l507: i32 = 0i32;
    let mut l508: i32 = 0i32;
    let mut l509: i32 = 0i32;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i32 = 0i32;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
    let mut l521: i64 = 0i64;
    let mut l522: i64 = 0i64;
    let mut l523: i32 = 0i32;
    let mut l524: i32 = 0i32;
    let mut l525: i32 = 0i32;
    let mut l526: i32 = 0i32;
    let mut l527: i32 = 0i32;
    let mut l528: i64 = 0i64;
    let mut l529: i64 = 0i64;
    let mut l530: i32 = 0i32;
    let mut l531: i32 = 0i32;
    let mut l532: i32 = 0i32;
    let mut l533: i32 = 0i32;
    let mut l534: i32 = 0i32;
    let mut l535: i32 = 0i32;
    let mut l536: i32 = 0i32;
    let mut l537: i32 = 0i32;
    let mut l538: i32 = 0i32;
    let mut l539: i32 = 0i32;
    let mut l540: i32 = 0i32;
    let mut l541: i32 = 0i32;
    let mut l542: i32 = 0i32;
    let mut l543: i32 = 0i32;
    let mut l544: i64 = 0i64;
    let mut l545: i32 = 0i32;
    let mut l546: i64 = 0i64;
    let mut l547: i64 = 0i64;
    let mut l548: i32 = 0i32;
    let mut l549: i64 = 0i64;
    let mut l550: i32 = 0i32;
    let mut l551: i32 = 0i32;
    let mut l552: i32 = 0i32;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
    let mut l555: i32 = 0i32;
    let mut l556: i32 = 0i32;
    let mut l557: i32 = 0i32;
    let mut l558: i32 = 0i32;
    let mut l559: i64 = 0i64;
    let mut l560: i32 = 0i32;
    let mut l561: i64 = 0i64;
    let mut l562: i64 = 0i64;
    let mut l563: i32 = 0i32;
    let mut l564: i64 = 0i64;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut l569: i32 = 0i32;
    let mut l570: i32 = 0i32;
    let mut l571: i32 = 0i32;
    let mut l572: i32 = 0i32;
    let mut l573: i32 = 0i32;
    let mut l574: i64 = 0i64;
    let mut l575: i64 = 0i64;
    let mut l576: i64 = 0i64;
    let mut l577: i64 = 0i64;
    let mut l578: i64 = 0i64;
    let mut l579: i64 = 0i64;
    let mut l580: i64 = 0i64;
    let mut l581: i64 = 0i64;
    let mut l582: i32 = 0i32;
    let mut l583: i32 = 0i32;
    let mut l584: i64 = 0i64;
    let mut l585: i32 = 0i32;
    let mut l586: i32 = 0i32;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i32 = 0i32;
    let mut l591: i32 = 0i32;
    let mut l592: i32 = 0i32;
    let mut l593: i64 = 0i64;
    let mut l594: i64 = 0i64;
    let mut l595: i64 = 0i64;
    let mut l596: i32 = 0i32;
    let mut l597: i32 = 0i32;
    let mut l598: i64 = 0i64;
    let mut l599: i32 = 0i32;
    let mut l600: i32 = 0i32;
    let mut l601: i32 = 0i32;
    let mut l602: i32 = 0i32;
    let mut l603: i32 = 0i32;
    let mut l604: i32 = 0i32;
    let mut l605: i32 = 0i32;
    let mut l606: i64 = 0i64;
    let mut l607: i64 = 0i64;
    let mut l608: i32 = 0i32;
    let mut l609: i32 = 0i32;
    let mut l610: i32 = 0i32;
    let mut l611: i32 = 0i32;
    let mut l612: i32 = 0i32;
    let mut l613: i32 = 0i32;
    let mut l614: i32 = 0i32;
    let mut l615: i32 = 0i32;
    let mut l616: i32 = 0i32;
    let mut l617: i32 = 0i32;
    let mut l618: i32 = 0i32;
    let mut l619: i32 = 0i32;
    let mut l620: i32 = 0i32;
    let mut l621: i32 = 0i32;
    let mut l622: i32 = 0i32;
    let mut l623: i32 = 0i32;
    let mut l624: i32 = 0i32;
    let mut l625: i32 = 0i32;
    let mut l626: i32 = 0i32;
    let mut l627: i32 = 0i32;
    let mut l628: i32 = 0i32;
    let mut l629: i64 = 0i64;
    let mut l630: i64 = 0i64;
    let mut l631: i32 = 0i32;
    let mut l632: i32 = 0i32;
    let mut l633: i32 = 0i32;
    let mut l634: i32 = 0i32;
    let mut l635: i32 = 0i32;
    let mut l636: i32 = 0i32;
    let mut l637: i32 = 0i32;
    let mut l638: i32 = 0i32;
    let mut l639: i32 = 0i32;
    let mut l640: i32 = 0i32;
    let mut l641: i32 = 0i32;
    let mut l642: i32 = 0i32;
    let mut l643: i32 = 0i32;
    let mut l644: i32 = 0i32;
    let mut l645: i32 = 0i32;
    let mut l646: i32 = 0i32;
    let mut l647: i32 = 0i32;
    let mut l648: i32 = 0i32;
    let mut l649: i32 = 0i32;
    let mut l650: i32 = 0i32;
    let mut l651: i32 = 0i32;
    let mut l652: i32 = 0i32;
    let mut l653: i32 = 0i32;
    let mut l654: i32 = 0i32;
    let mut l655: i32 = 0i32;
    let mut l656: i32 = 0i32;
    let mut l657: i32 = 0i32;
    let mut l658: i32 = 0i32;
    let mut l659: i64 = 0i64;
    let mut l660: i32 = 0i32;
    let mut l661: i32 = 0i32;
    let mut l662: i32 = 0i32;
    let mut l663: i32 = 0i32;
    let mut l664: i32 = 0i32;
    let mut l665: i32 = 0i32;
    let mut l666: i32 = 0i32;
    let mut l667: i64 = 0i64;
    let mut l668: i64 = 0i64;
    let mut l669: i32 = 0i32;
    let mut l670: i64 = 0i64;
    let mut l671: i32 = 0i32;
    let mut l672: i32 = 0i32;
    let mut l673: i32 = 0i32;
    let mut l674: i32 = 0i32;
    let mut l675: i32 = 0i32;
    let mut l676: i32 = 0i32;
    let mut l677: i32 = 0i32;
    let mut l678: i32 = 0i32;
    let mut l679: i32 = 0i32;
    let mut l680: i64 = 0i64;
    let mut l681: i64 = 0i64;
    let mut l682: i32 = 0i32;
    let mut l683: i64 = 0i64;
    let mut l684: i64 = 0i64;
    let mut l685: i64 = 0i64;
    let mut l686: i64 = 0i64;
    let mut l687: i64 = 0i64;
    let mut l688: i64 = 0i64;
    let mut l689: i32 = 0i32;
    let mut l690: i32 = 0i32;
    let mut l691: i64 = 0i64;
    let mut l692: i32 = 0i32;
    let mut l693: i32 = 0i32;
    let mut l694: i32 = 0i32;
    let mut l695: i32 = 0i32;
    let mut l696: i32 = 0i32;
    let mut l697: i32 = 0i32;
    let mut l698: i32 = 0i32;
    let mut l699: i32 = 0i32;
    let mut l700: i64 = 0i64;
    let mut l701: i64 = 0i64;
    let mut l702: i64 = 0i64;
    let mut l703: i32 = 0i32;
    let mut l704: i32 = 0i32;
    let mut l705: i64 = 0i64;
    let mut l706: i32 = 0i32;
    let mut l707: i32 = 0i32;
    let mut l708: i32 = 0i32;
    let mut l709: i32 = 0i32;
    let mut l710: i32 = 0i32;
    let mut l711: i32 = 0i32;
    let mut l712: i32 = 0i32;
    let mut l713: i64 = 0i64;
    let mut l714: i64 = 0i64;
    let mut l715: i32 = 0i32;
    let mut l716: i32 = 0i32;
    let mut l717: i32 = 0i32;
    let mut l718: i32 = 0i32;
    let mut l719: i32 = 0i32;
    let mut l720: i32 = 0i32;
    let mut l721: i32 = 0i32;
    let mut l722: i32 = 0i32;
    let mut l723: i32 = 0i32;
    let mut l724: i32 = 0i32;
    let mut l725: i32 = 0i32;
    let mut l726: i32 = 0i32;
    let mut l727: i32 = 0i32;
    let mut l728: i32 = 0i32;
    let mut l729: i32 = 0i32;
    let mut l730: i32 = 0i32;
    let mut l731: i32 = 0i32;
    let mut l732: i32 = 0i32;
    let mut l733: i32 = 0i32;
    let mut l734: i32 = 0i32;
    let mut l735: i32 = 0i32;
    let mut l736: i64 = 0i64;
    let mut l737: i64 = 0i64;
    let mut l738: i32 = 0i32;
    let mut l739: i64 = 0i64;
    let mut l740: i32 = 0i32;
    let mut l741: i32 = 0i32;
    let mut l742: i64 = 0i64;
    let mut l743: i32 = 0i32;
    let mut l744: i64 = 0i64;
    let mut l745: i64 = 0i64;
    let mut l746: i64 = 0i64;
    let mut l747: i64 = 0i64;
    let mut l748: i64 = 0i64;
    let mut l749: i64 = 0i64;
    let mut l750: i64 = 0i64;
    let mut l751: i64 = 0i64;
    let mut l752: i64 = 0i64;
    let mut l753: i64 = 0i64;
    let mut l754: i64 = 0i64;
    let mut l755: i64 = 0i64;
    let mut l756: i32 = 0i32;
    let mut l757: i32 = 0i32;
    let mut l758: i64 = 0i64;
    let mut l759: i32 = 0i32;
    let mut l760: i32 = 0i32;
    let mut l761: i32 = 0i32;
    let mut l762: i32 = 0i32;
    let mut l763: i32 = 0i32;
    let mut l764: i32 = 0i32;
    let mut l765: i32 = 0i32;
    let mut l766: i32 = 0i32;
    let mut l767: i32 = 0i32;
    let mut l768: i64 = 0i64;
    let mut l769: i64 = 0i64;
    let mut l770: i64 = 0i64;
    let mut l771: i32 = 0i32;
    let mut l772: i32 = 0i32;
    let mut l773: i64 = 0i64;
    let mut l774: i32 = 0i32;
    let mut l775: i32 = 0i32;
    let mut l776: i32 = 0i32;
    let mut l777: i32 = 0i32;
    let mut l778: i32 = 0i32;
    let mut l779: i32 = 0i32;
    let mut l780: i32 = 0i32;
    let mut l781: i64 = 0i64;
    let mut l782: i64 = 0i64;
    let mut l783: i32 = 0i32;
    let mut l784: i32 = 0i32;
    let mut l785: i32 = 0i32;
    let mut l786: i32 = 0i32;
    let mut l787: i32 = 0i32;
    let mut l788: i32 = 0i32;
    let mut l789: i32 = 0i32;
    let mut l790: i32 = 0i32;
    let mut l791: i32 = 0i32;
    let mut l792: i32 = 0i32;
    let mut l793: i32 = 0i32;
    let mut l794: i32 = 0i32;
    let mut l795: i32 = 0i32;
    let mut l796: i32 = 0i32;
    let mut l797: i32 = 0i32;
    let mut l798: i32 = 0i32;
    let mut l799: i32 = 0i32;
    let mut l800: i32 = 0i32;
    let mut l801: i32 = 0i32;
    let mut l802: i32 = 0i32;
    let mut l803: i32 = 0i32;
    let mut l804: i64 = 0i64;
    let mut l805: i64 = 0i64;
    let mut l806: i64 = 0i64;
    let mut l807: i64 = 0i64;
    let mut l808: i64 = 0i64;
    let mut l809: i64 = 0i64;
    let mut l810: i64 = 0i64;
    let mut l811: i64 = 0i64;
    let mut l812: i32 = 0i32;
    let mut l813: i32 = 0i32;
    let mut l814: i64 = 0i64;
    let mut l815: i32 = 0i32;
    let mut l816: i32 = 0i32;
    let mut l817: i32 = 0i32;
    let mut l818: i32 = 0i32;
    let mut l819: i32 = 0i32;
    let mut l820: i32 = 0i32;
    let mut l821: i32 = 0i32;
    let mut l822: i32 = 0i32;
    let mut l823: i32 = 0i32;
    let mut l824: i64 = 0i64;
    let mut l825: i64 = 0i64;
    let mut l826: i64 = 0i64;
    let mut l827: i32 = 0i32;
    let mut l828: i32 = 0i32;
    let mut l829: i64 = 0i64;
    let mut l830: i32 = 0i32;
    let mut l831: i32 = 0i32;
    let mut l832: i32 = 0i32;
    let mut l833: i32 = 0i32;
    let mut l834: i32 = 0i32;
    let mut l835: i32 = 0i32;
    let mut l836: i32 = 0i32;
    let mut l837: i64 = 0i64;
    let mut l838: i64 = 0i64;
    let mut l839: i32 = 0i32;
    let mut l840: i32 = 0i32;
    let mut l841: i32 = 0i32;
    let mut l842: i32 = 0i32;
    let mut l843: i32 = 0i32;
    let mut l844: i32 = 0i32;
    let mut l845: i32 = 0i32;
    let mut l846: i32 = 0i32;
    let mut l847: i32 = 0i32;
    let mut l848: i32 = 0i32;
    let mut l849: i32 = 0i32;
    let mut l850: i32 = 0i32;
    let mut l851: i32 = 0i32;
    let mut l852: i32 = 0i32;
    let mut l853: i32 = 0i32;
    let mut l854: i32 = 0i32;
    let mut l855: i32 = 0i32;
    let mut l856: i32 = 0i32;
    let mut l857: i32 = 0i32;
    let mut l858: i32 = 0i32;
    let mut l859: i32 = 0i32;
    let mut l860: i32 = 0i32;
    let mut l861: i32 = 0i32;
    let mut l862: i32 = 0i32;
    let mut l863: i32 = 0i32;
    let mut l864: i32 = 0i32;
    let mut l865: i32 = 0i32;
    let mut l866: i32 = 0i32;
    let mut l867: i32 = 0i32;
    let mut l868: i32 = 0i32;
    let mut l869: i32 = 0i32;
    let mut l870: i32 = 0i32;
    let mut l871: i32 = 0i32;
    let mut l872: i32 = 0i32;
    let mut l873: i64 = 0i64;
    let mut l874: i64 = 0i64;
    let mut l875: i64 = 0i64;
    let mut l876: i64 = 0i64;
    let mut l877: i64 = 0i64;
    let mut l878: i64 = 0i64;
    let mut l879: i64 = 0i64;
    let mut l880: i64 = 0i64;
    let mut l881: i64 = 0i64;
    let mut l882: i64 = 0i64;
    let mut l883: i64 = 0i64;
    let mut l884: i64 = 0i64;
    let mut l885: i32 = 0i32;
    let mut l886: i32 = 0i32;
    let mut l887: i64 = 0i64;
    let mut l888: i32 = 0i32;
    let mut l889: i32 = 0i32;
    let mut l890: i32 = 0i32;
    let mut l891: i32 = 0i32;
    let mut l892: i32 = 0i32;
    let mut l893: i32 = 0i32;
    let mut l894: i32 = 0i32;
    let mut l895: i32 = 0i32;
    let mut l896: i64 = 0i64;
    let mut l897: i64 = 0i64;
    let mut l898: i64 = 0i64;
    let mut l899: i64 = 0i64;
    let mut l900: i64 = 0i64;
    let mut l901: i32 = 0i32;
    let mut l902: i64 = 0i64;
    let mut l903: i64 = 0i64;
    let mut l904: i32 = 0i32;
    let mut l905: i64 = 0i64;
    let mut l906: i32 = 0i32;
    let mut l907: i32 = 0i32;
    let mut l908: i32 = 0i32;
    let mut l909: i32 = 0i32;
    let mut l910: i32 = 0i32;
    let mut l911: i32 = 0i32;
    let mut l912: i32 = 0i32;
    let mut l913: i32 = 0i32;
    let mut l914: i32 = 0i32;
    let mut l915: i32 = 0i32;
    let mut l916: i64 = 0i64;
    let mut l917: i64 = 0i64;
    let mut l918: i64 = 0i64;
    let mut l919: i32 = 0i32;
    let mut l920: i32 = 0i32;
    let mut l921: i64 = 0i64;
    let mut l922: i32 = 0i32;
    let mut l923: i32 = 0i32;
    let mut l924: i32 = 0i32;
    let mut l925: i32 = 0i32;
    let mut l926: i32 = 0i32;
    let mut l927: i32 = 0i32;
    let mut l928: i32 = 0i32;
    let mut l929: i64 = 0i64;
    let mut l930: i64 = 0i64;
    let mut l931: i32 = 0i32;
    let mut l932: i32 = 0i32;
    let mut l933: i32 = 0i32;
    let mut l934: i32 = 0i32;
    let mut l935: i32 = 0i32;
    let mut l936: i32 = 0i32;
    let mut l937: i32 = 0i32;
    let mut l938: i32 = 0i32;
    let mut l939: i32 = 0i32;
    let mut l940: i32 = 0i32;
    let mut l941: i32 = 0i32;
    let mut l942: i32 = 0i32;
    let mut l943: i32 = 0i32;
    let mut l944: i32 = 0i32;
    let mut l945: i32 = 0i32;
    let mut l946: i32 = 0i32;
    let mut l947: i32 = 0i32;
    let mut l948: i32 = 0i32;
    let mut l949: i32 = 0i32;
    let mut l950: i32 = 0i32;
    let mut l951: i32 = 0i32;
    let mut l952: i64 = 0i64;
    let mut l953: i64 = 0i64;
    let mut l954: i32 = 0i32;
    let mut l955: i32 = 0i32;
    let mut l956: i32 = 0i32;
    let mut l957: i32 = 0i32;
    let mut l958: i32 = 0i32;
    let mut l959: i32 = 0i32;
    let mut l960: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l0;
            l6 = 1i32;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 4u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l10 = s_i32_0;
    l11 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l12 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l14 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    l16 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    l18 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    l20 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    l22 = l23;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l24 = l25;
    l26 = l10;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    l28 = s_i32_0;
    l29 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l29, l28) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
            l30 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l30, 20u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                l33 = s_i32_0;
                l34 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l34, l33) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l32, ops::i32_mul(l34, 4i32)), 0u32)?;
                        l35 = s_i32_0;
                        'blk_7: {
                            l36 = l24;
                            l37 = l35;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l36, l37, host)?;
                            l24 = s_i32_0;
                        }
                        l34 = ops::i32_add(l34, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l30, 16u32)?;
                l38 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                l40 = s_i32_0;
                l41 = 0i32;
                'blk_8: {
                    'blk_9: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l41, l40) != 0 {
                            break 'blk_8;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l39, ops::i32_mul(l41, 4i32)), 0u32)?;
                        l42 = s_i32_0;
                        'blk_10: {
                            l43 = l16;
                            l44 = l42;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l43, l44, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l16, host)?;
                                    l46 = s_i64_0;
                                    l47 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l46, l47, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                    l45 = s_i32_0;
                                    l48 = l45;
                                    l49 = l16;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l48, l49, host)?;
                                    l50 = l45;
                                    l51 = l42;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l50, l51, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l45, host)?;
                                    l16 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                    l53 = s_i64_0;
                                    l54 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l53, l54, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                    l52 = s_i32_0;
                                    l55 = l52;
                                    l56 = l18;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l55, l56, host)?;
                                    l57 = l52;
                                    l58 = l42;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l57, l58, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l52, host)?;
                                    l18 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l41 = ops::i32_add(l41, 1i32);
                        continue 'blk_9;
                        break 'blk_9;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l30, 24u32)?;
                l59 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                l60 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                l61 = s_i32_0;
                l62 = 0i32;
                'blk_12: {
                    'blk_13: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l62, l61) != 0 {
                            break 'blk_12;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l60, ops::i32_mul(l62, 4i32)), 0u32)?;
                        l63 = s_i32_0;
                        'blk_14: {
                            l64 = l22;
                            l65 = l63;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l64, l65, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    l66 = l22;
                                    l67 = l63;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l66, l67, host)?;
                                    l22 = s_i32_0;
                                    l68 = l20;
                                    l69 = l63;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l68, l69, host)?;
                                    l20 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l62 = ops::i32_add(l62, 1i32);
                        continue 'blk_13;
                        break 'blk_13;
                    }
                }
            }
            l29 = ops::i32_add(l29, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l70 = 0i64;
    l71 = 0i64;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            l72 = l70;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
            l73 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l72, l73, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l74 = l71;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l20, host)?;
                    l75 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l74, l75, host)?;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_16;
            }
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    l76 = l70;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                    l77 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l76, l77, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_19;
                    }
                    l78 = l18;
                    l79 = l70;
                    l80 = l79;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l78, host)?;
                    l81 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l80, l81, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            l82 = 1i32;
                            l83 = l78;
                            l84 = l79;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l83, l84, host)?;
                            l85 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store8(vm, 0, l86, 0u32, l82)?;
                            ops::i32_store(vm, 0, l86, 4u32, l85)?;
                            s_i32_0 = l86;
                        } else {
                            l87 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l88 = s_i32_0;
                            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                            ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                            l89 = l88;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l90 = s_i32_0;
                            ops::i32_store8(vm, 0, l90, 0u32, l87)?;
                            ops::i32_store(vm, 0, l90, 4u32, l89)?;
                            s_i32_0 = l90;
                        }
                    }
                    l91 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                            l92 = s_i32_0;
                            s_i32_0 = l92;
                        } else {
                            break 'blk_19;
                        }
                    }
                    l93 = s_i32_0;
                    l94 = l70;
                    l95 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l94, l95, host)?;
                    l70 = s_i64_0;
                    l96 = l14;
                    l97 = l93;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l96, l97, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            continue 'blk_20;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l14, host)?;
                    l99 = s_i64_0;
                    l100 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l99, l100, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                    l98 = s_i32_0;
                    l101 = l98;
                    l102 = l14;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l101, l102, host)?;
                    l103 = l98;
                    l104 = l93;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l103, l104, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l98, host)?;
                    l14 = s_i32_0;
                    l105 = l93;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l105, host)?;
                    l106 = s_i32_0;
                    l107 = l11;
                    l108 = l106;
                    l109 = l2;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l107, l108, l109, host)?;
                    l110 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l110, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l111 = l11;
                            l112 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l110, 12u32)?;
                            l113 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store(vm, 0, l114, 0u32, l111)?;
                            ops::i32_store8(vm, 0, l114, 4u32, l112)?;
                            ops::i32_store(vm, 0, l114, 8u32, l113)?;
                            l115 = l114;
                            return Ok(l115);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l110, 8u32)?;
                    l116 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l116, 0u32)?;
                    l117 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
                    l118 = s_i32_0;
                    l119 = 0i32;
                    'blk_25: {
                        'blk_26: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l119, l118) != 0 {
                                break 'blk_25;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l117, ops::i32_mul(l119, 4i32)), 0u32)?;
                            l120 = s_i32_0;
                            'blk_27: {
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l12, host)?;
                                l122 = s_i64_0;
                                l123 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l122, l123, host)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                l121 = s_i32_0;
                                l124 = l121;
                                l125 = l12;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l124, l125, host)?;
                                l126 = l121;
                                l127 = l120;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l126, l127, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l121, host)?;
                                l12 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l120, 20u32)?;
                                l128 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
                                l129 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l128, 4u32)?;
                                l130 = s_i32_0;
                                l131 = 0i32;
                                'blk_28: {
                                    'blk_29: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l131, l130) != 0 {
                                            break 'blk_28;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l129, ops::i32_mul(l131, 4i32)), 0u32)?;
                                        l132 = s_i32_0;
                                        'blk_30: {
                                            l133 = l24;
                                            l134 = l132;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l133, l134, host)?;
                                            l24 = s_i32_0;
                                        }
                                        l131 = ops::i32_add(l131, 1i32);
                                        continue 'blk_29;
                                        break 'blk_29;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l120, 16u32)?;
                                l135 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l135, 0u32)?;
                                l136 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
                                l137 = s_i32_0;
                                l138 = 0i32;
                                'blk_31: {
                                    'blk_32: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l138, l137) != 0 {
                                            break 'blk_31;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l136, ops::i32_mul(l138, 4i32)), 0u32)?;
                                        l139 = s_i32_0;
                                        'blk_33: {
                                            l140 = l16;
                                            l141 = l139;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l140, l141, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                            'blk_34: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l16, host)?;
                                                    l143 = s_i64_0;
                                                    l144 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l143, l144, host)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                                    l142 = s_i32_0;
                                                    l145 = l142;
                                                    l146 = l16;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l145, l146, host)?;
                                                    l147 = l142;
                                                    l148 = l139;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l147, l148, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l142, host)?;
                                                    l16 = s_i32_0;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                                    l150 = s_i64_0;
                                                    l151 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l150, l151, host)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                                    l149 = s_i32_0;
                                                    l152 = l149;
                                                    l153 = l18;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l152, l153, host)?;
                                                    l154 = l149;
                                                    l155 = l139;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l154, l155, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l149, host)?;
                                                    l18 = s_i32_0;
                                                } else {
                                                }
                                            }
                                        }
                                        l138 = ops::i32_add(l138, 1i32);
                                        continue 'blk_32;
                                        break 'blk_32;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l120, 24u32)?;
                                l156 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l156, 0u32)?;
                                l157 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l156, 4u32)?;
                                l158 = s_i32_0;
                                l159 = 0i32;
                                'blk_35: {
                                    'blk_36: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l159, l158) != 0 {
                                            break 'blk_35;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l157, ops::i32_mul(l159, 4i32)), 0u32)?;
                                        l160 = s_i32_0;
                                        'blk_37: {
                                            l161 = l22;
                                            l162 = l160;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l161, l162, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                            'blk_38: {
                                                if s_i32_0 != 0 {
                                                    l163 = l22;
                                                    l164 = l160;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l163, l164, host)?;
                                                    l22 = s_i32_0;
                                                    l165 = l20;
                                                    l166 = l160;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l165, l166, host)?;
                                                    l20 = s_i32_0;
                                                } else {
                                                }
                                            }
                                        }
                                        l159 = ops::i32_add(l159, 1i32);
                                        continue 'blk_36;
                                        break 'blk_36;
                                    }
                                }
                            }
                            l119 = ops::i32_add(l119, 1i32);
                            continue 'blk_26;
                            break 'blk_26;
                        }
                    }
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            l167 = l71;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l20, host)?;
            l168 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l167, l168, host)?;
            'blk_39: {
                if s_i32_0 != 0 {
                    l169 = l20;
                    l170 = l71;
                    l171 = l170;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l169, host)?;
                    l172 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l171, l172, host)?;
                    'blk_40: {
                        if s_i32_0 != 0 {
                            l173 = 1i32;
                            l174 = l169;
                            l175 = l170;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l174, l175, host)?;
                            l176 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l177 = s_i32_0;
                            ops::i32_store8(vm, 0, l177, 0u32, l173)?;
                            ops::i32_store(vm, 0, l177, 4u32, l176)?;
                            s_i32_0 = l177;
                        } else {
                            l178 = 0i32;
                            l179 = 0i64;
                            l180 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l181 = s_i32_0;
                            ops::i64_store(vm, 0, l181, 0u32, l179)?;
                            ops::i64_store(vm, 0, l181, 8u32, l180)?;
                            l182 = l181;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l183 = s_i32_0;
                            ops::i32_store8(vm, 0, l183, 0u32, l178)?;
                            ops::i32_store(vm, 0, l183, 4u32, l182)?;
                            s_i32_0 = l183;
                        }
                    }
                    l184 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l184, 0u32)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l184, 4u32)?;
                            l185 = s_i32_0;
                            s_i32_0 = l185;
                        } else {
                            l186 = 0i64;
                            l187 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l188 = s_i32_0;
                            ops::i64_store(vm, 0, l188, 0u32, l186)?;
                            ops::i64_store(vm, 0, l188, 8u32, l187)?;
                            s_i32_0 = l188;
                        }
                    }
                    l189 = s_i32_0;
                    l190 = l71;
                    l191 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l190, l191, host)?;
                    l71 = s_i64_0;
                    l192 = l24;
                    l193 = l189;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l192, l193, host)?;
                    'blk_42: {
                        if s_i32_0 != 0 {
                            continue 'blk_17;
                        } else {
                        }
                    }
                    l194 = l189;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l194, host)?;
                    l195 = s_i32_0;
                    l196 = l11;
                    l197 = l195;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l196, l197, host)?;
                    l198 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l198, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l198, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    'blk_43: {
                        if s_i32_0 != 0 {
                            l199 = l11;
                            l200 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l198, 12u32)?;
                            l201 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l202 = s_i32_0;
                            ops::i32_store(vm, 0, l202, 0u32, l199)?;
                            ops::i32_store8(vm, 0, l202, 4u32, l200)?;
                            ops::i32_store(vm, 0, l202, 8u32, l201)?;
                            l203 = l202;
                            return Ok(l203);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l198, 5u32)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                            l204 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l204, host)?;
                            l205 = s_i32_0;
                            l206 = l16;
                            l207 = l205;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l206, l207, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            'blk_45: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l16, host)?;
                                    l209 = s_i64_0;
                                    l210 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l209, l210, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                    l208 = s_i32_0;
                                    l211 = l208;
                                    l212 = l16;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l211, l212, host)?;
                                    l213 = l208;
                                    l214 = l205;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l213, l214, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l208, host)?;
                                    l16 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                    l216 = s_i64_0;
                                    l217 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l216, l217, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                    l215 = s_i32_0;
                                    l218 = l215;
                                    l219 = l18;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l218, l219, host)?;
                                    l220 = l215;
                                    l221 = l205;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l220, l221, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l215, host)?;
                                    l18 = s_i32_0;
                                } else {
                                }
                            }
                            continue 'blk_17;
                        } else {
                        }
                    }
                    l222 = l11;
                    l223 = l195;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l222, l223, host)?;
                    l224 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l224, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l224, 4u32)?;
                    l225 = s_i32_0;
                    l226 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l225, l226, host)?;
                    'blk_46: {
                        if s_i32_0 != 0 {
                            l227 = l11;
                            l228 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l224, 8u32)?;
                            l229 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l230 = s_i32_0;
                            ops::i32_store(vm, 0, l230, 0u32, l227)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l230, 4u32, l228)?;
                            ops::i32_store(vm, 0, l230, 8u32, l229)?;
                            l231 = l230;
                            return Ok(l231);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l224, 4u32)?;
                    l232 = s_i32_0;
                    l233 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l232, l233, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            continue 'blk_17;
                        } else {
                        }
                    }
                    l234 = l195;
                    l235 = l189;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l224, 8u32)?;
                    l236 = s_i32_0;
                    l237 = l2;
                    l238 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, l234, l235, l236, l237, l238, host)?;
                    l239 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l239, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    'blk_48: {
                        if s_i32_0 != 0 {
                            continue 'blk_17;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l239, 4u32)?;
                    l240 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l240, 0u32)?;
                    l241 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l240, 4u32)?;
                    l242 = s_i32_0;
                    l243 = 0i32;
                    'blk_49: {
                        'blk_50: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l243, l242) != 0 {
                                break 'blk_49;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l241, ops::i32_mul(l243, 4i32)), 0u32)?;
                            l244 = s_i32_0;
                            'blk_51: {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
                                'blk_52: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l244, 8u32)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_53: {
                                    if s_i32_0 != 0 {
                                        break 'blk_51;
                                    } else {
                                    }
                                }
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 24usize, 24i64, host)?;
                                l245 = s_i32_0;
                                l246 = l245;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 26i32, host)?;
                                l247 = s_i32_0;
                                ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
                                ops::i32_store(vm, 0, l247, 4u32, 10i32)?;
                                ops::i32_store(vm, 0, l247, 8u32, 10i32)?;
                                ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l247, 16u32, 7232614358460819236i64)?;
                                ops::i32_store8(vm, 0, l247, 24u32, 99i32)?;
                                ops::i32_store8(vm, 0, l247, 25u32, 95i32)?;
                                l248 = l247;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l246, l248, host)?;
                                l249 = l245;
                                l250 = l195;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l250, host)?;
                                l251 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l249, l251, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l245, host)?;
                                l252 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l244, 8u32)?;
                                l253 = s_i32_0;
                                l254 = 1i32;
                                l255 = l252;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                l256 = s_i32_0;
                                ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
                                ops::i32_store(vm, 0, l256, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l256, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l256, 16u32, l255)?;
                                l257 = l256;
                                s_i32_0 = ops::i32_load(vm, 0, l244, 16u32)?;
                                l258 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l244, 28u32)?;
                                l259 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l253, l254, l257, l258, l259, host)?;
                                l260 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l244, 8u32)?;
                                l261 = s_i32_0;
                                l262 = 0i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l244, 9u32)?;
                                l263 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l244, 10u32)?;
                                l264 = s_i32_0;
                                l265 = l189;
                                l266 = l252;
                                l267 = l252;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                l268 = s_i32_0;
                                ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
                                ops::i32_store(vm, 0, l268, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l268, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l268, 16u32, l267)?;
                                l269 = l268;
                                s_i32_0 = ops::i32_load(vm, 0, l244, 12u32)?;
                                l270 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l244, 20u32)?;
                                l271 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l244, 24u32)?;
                                l272 = s_i32_0;
                                l273 = l260;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                l274 = s_i32_0;
                                ops::i32_store8(vm, 0, l274, 0u32, l261)?;
                                ops::i32_store8(vm, 0, l274, 1u32, l262)?;
                                ops::i32_store8(vm, 0, l274, 2u32, l263)?;
                                ops::i32_store8(vm, 0, l274, 3u32, l264)?;
                                ops::i32_store(vm, 0, l274, 4u32, l265)?;
                                ops::i32_store(vm, 0, l274, 8u32, l266)?;
                                ops::i32_store(vm, 0, l274, 12u32, l269)?;
                                ops::i32_store(vm, 0, l274, 16u32, l270)?;
                                ops::i32_store(vm, 0, l274, 20u32, l271)?;
                                ops::i32_store(vm, 0, l274, 24u32, l272)?;
                                ops::i32_store(vm, 0, l274, 28u32, l273)?;
                                l275 = l274;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l12, host)?;
                                l277 = s_i64_0;
                                l278 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l277, l278, host)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                l276 = s_i32_0;
                                l279 = l276;
                                l280 = l12;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l279, l280, host)?;
                                l281 = l276;
                                l282 = l275;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l281, l282, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l276, host)?;
                                l12 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l244, 20u32)?;
                                l283 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l283, 0u32)?;
                                l284 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l283, 4u32)?;
                                l285 = s_i32_0;
                                l286 = 0i32;
                                'blk_54: {
                                    'blk_55: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l286, l285) != 0 {
                                            break 'blk_54;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l284, ops::i32_mul(l286, 4i32)), 0u32)?;
                                        l287 = s_i32_0;
                                        'blk_56: {
                                            l288 = l24;
                                            l289 = l287;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l288, l289, host)?;
                                            l24 = s_i32_0;
                                        }
                                        l286 = ops::i32_add(l286, 1i32);
                                        continue 'blk_55;
                                        break 'blk_55;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l244, 12u32)?;
                                l290 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l290, 0u32)?;
                                l291 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l290, 4u32)?;
                                l292 = s_i32_0;
                                l293 = 0i32;
                                'blk_57: {
                                    'blk_58: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l293, l292) != 0 {
                                            break 'blk_57;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l291, ops::i32_mul(l293, 4i32)), 0u32)?;
                                        l294 = s_i32_0;
                                        'blk_59: {
                                            l295 = l16;
                                            l296 = l294;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l295, l296, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                            'blk_60: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l16, host)?;
                                                    l298 = s_i64_0;
                                                    l299 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l298, l299, host)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                                    l297 = s_i32_0;
                                                    l300 = l297;
                                                    l301 = l16;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l300, l301, host)?;
                                                    l302 = l297;
                                                    l303 = l294;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l302, l303, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l297, host)?;
                                                    l16 = s_i32_0;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l18, host)?;
                                                    l305 = s_i64_0;
                                                    l306 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l305, l306, host)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                                    l304 = s_i32_0;
                                                    l307 = l304;
                                                    l308 = l18;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l307, l308, host)?;
                                                    l309 = l304;
                                                    l310 = l294;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l309, l310, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l304, host)?;
                                                    l18 = s_i32_0;
                                                } else {
                                                }
                                            }
                                        }
                                        l293 = ops::i32_add(l293, 1i32);
                                        continue 'blk_58;
                                        break 'blk_58;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l244, 24u32)?;
                                l311 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l311, 0u32)?;
                                l312 = s_i32_0;
                                vm.deduct_1(host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l311, 4u32)?;
                                l313 = s_i32_0;
                                l314 = 0i32;
                                'blk_61: {
                                    'blk_62: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l314, l313) != 0 {
                                            break 'blk_61;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l312, ops::i32_mul(l314, 4i32)), 0u32)?;
                                        l315 = s_i32_0;
                                        'blk_63: {
                                            l316 = l22;
                                            l317 = l315;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l316, l317, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                            'blk_64: {
                                                if s_i32_0 != 0 {
                                                    l318 = l22;
                                                    l319 = l315;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l318, l319, host)?;
                                                    l22 = s_i32_0;
                                                    l320 = l20;
                                                    l321 = l315;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l320, l321, host)?;
                                                    l20 = s_i32_0;
                                                } else {
                                                }
                                            }
                                        }
                                        l314 = ops::i32_add(l314, 1i32);
                                        continue 'blk_62;
                                        break 'blk_62;
                                    }
                                }
                            }
                            l243 = ops::i32_add(l243, 1i32);
                            continue 'blk_50;
                            break 'blk_50;
                        }
                    }
                } else {
                }
            }
            continue 'blk_17;
            break 'blk_17;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l12, host)?;
    l322 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, l322, host)?;
    l323 = s_i32_0;
    l324 = l323;
    l325 = l12;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l324, l325, host)?;
    l327 = 0i32;
    l328 = l322;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 28usize, l327, l328, host)?;
    l326 = s_i32_0;
    l329 = 1i32;
    'blk_65: {
        'blk_66: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l329) != 0 {
                break 'blk_65;
            }
            l329 = 0i32;
            l330 = 0i64;
            'blk_67: {
                'blk_68: loop {
                    vm.deduct_1(host)?;
                    l331 = l330;
                    l332 = l322;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l331, l332, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_67;
                    }
                    l333 = l330;
                    l334 = l333;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l326, host)?;
                    l335 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l334, l335, host)?;
                    'blk_69: {
                        if s_i32_0 != 0 {
                            l336 = 1i32;
                            l337 = l326;
                            l338 = l333;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l337, l338, host)?;
                            l339 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l340 = s_i32_0;
                            ops::i32_store8(vm, 0, l340, 0u32, l336)?;
                            ops::i32_store8(vm, 0, l340, 1u32, l339)?;
                            s_i32_0 = l340;
                        } else {
                            l341 = 0i32;
                            l342 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l343 = s_i32_0;
                            ops::i32_store8(vm, 0, l343, 0u32, l341)?;
                            ops::i32_store8(vm, 0, l343, 1u32, l342)?;
                            s_i32_0 = l343;
                        }
                    }
                    l344 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                    'blk_70: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l344, 1u32)?;
                            l345 = s_i32_0;
                            s_i32_0 = l345;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l346 = s_i32_0;
                    l347 = l330;
                    l348 = l347;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l323, host)?;
                    l349 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l348, l349, host)?;
                    'blk_71: {
                        if s_i32_0 != 0 {
                            l350 = 1i32;
                            l351 = l323;
                            l352 = l347;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 31usize, l351, l352, host)?;
                            l353 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l354 = s_i32_0;
                            ops::i32_store8(vm, 0, l354, 0u32, l350)?;
                            ops::i32_store(vm, 0, l354, 4u32, l353)?;
                            s_i32_0 = l354;
                        } else {
                            l355 = 0i32;
                            l356 = 0i32;
                            l357 = 0i32;
                            l358 = 0i32;
                            l359 = 0i32;
                            l360 = 0i64;
                            l361 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l362 = s_i32_0;
                            ops::i64_store(vm, 0, l362, 0u32, l360)?;
                            ops::i64_store(vm, 0, l362, 8u32, l361)?;
                            l363 = l362;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l364 = s_i32_0;
                            ops::i32_store(vm, 0, l364, 0u32, ops::i32_add(l364, 16i32))?;
                            ops::i32_store(vm, 0, l364, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l364, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l364, 12u32, 1i32)?;
                            l365 = l364;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l366 = s_i32_0;
                            ops::i32_store(vm, 0, l366, 0u32, ops::i32_add(l366, 16i32))?;
                            ops::i32_store(vm, 0, l366, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l366, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l366, 12u32, 1i32)?;
                            l367 = l366;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l368 = s_i32_0;
                            ops::i32_store(vm, 0, l368, 0u32, ops::i32_add(l368, 16i32))?;
                            ops::i32_store(vm, 0, l368, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l368, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l368, 12u32, 1i32)?;
                            l369 = l368;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l370 = s_i32_0;
                            ops::i32_store(vm, 0, l370, 0u32, ops::i32_add(l370, 16i32))?;
                            ops::i32_store(vm, 0, l370, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l370, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l370, 12u32, 1i32)?;
                            l371 = l370;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l372 = s_i32_0;
                            ops::i32_store(vm, 0, l372, 0u32, ops::i32_add(l372, 16i32))?;
                            ops::i32_store(vm, 0, l372, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l372, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l372, 12u32, 1i32)?;
                            l373 = l372;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l374 = s_i32_0;
                            ops::i32_store(vm, 0, l374, 0u32, ops::i32_add(l374, 16i32))?;
                            ops::i32_store(vm, 0, l374, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l374, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l374, 12u32, 1i32)?;
                            l375 = l374;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                            l376 = s_i32_0;
                            ops::i32_store8(vm, 0, l376, 0u32, l356)?;
                            ops::i32_store8(vm, 0, l376, 1u32, l357)?;
                            ops::i32_store8(vm, 0, l376, 2u32, l358)?;
                            ops::i32_store8(vm, 0, l376, 3u32, l359)?;
                            ops::i32_store(vm, 0, l376, 4u32, l363)?;
                            ops::i32_store(vm, 0, l376, 8u32, l365)?;
                            ops::i32_store(vm, 0, l376, 12u32, l367)?;
                            ops::i32_store(vm, 0, l376, 16u32, l369)?;
                            ops::i32_store(vm, 0, l376, 20u32, l371)?;
                            ops::i32_store(vm, 0, l376, 24u32, l373)?;
                            ops::i32_store(vm, 0, l376, 28u32, l375)?;
                            l377 = l376;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l378 = s_i32_0;
                            ops::i32_store8(vm, 0, l378, 0u32, l355)?;
                            ops::i32_store(vm, 0, l378, 4u32, l377)?;
                            s_i32_0 = l378;
                        }
                    }
                    l379 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l379, 0u32)?;
                    'blk_72: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l379, 4u32)?;
                            l380 = s_i32_0;
                            s_i32_0 = l380;
                        } else {
                            break 'blk_67;
                        }
                    }
                    l381 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l346, host)?;
                    'blk_73: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l381, 4u32)?;
                            l382 = s_i32_0;
                            l383 = 0i64;
                            l384 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l385 = s_i32_0;
                            ops::i64_store(vm, 0, l385, 0u32, l383)?;
                            ops::i64_store(vm, 0, l385, 8u32, l384)?;
                            l386 = l385;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l382, l386, host)?;
                            'blk_74: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l381, 2u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_75: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l381, 4u32)?;
                            l387 = s_i32_0;
                            l388 = 0i64;
                            l389 = -1i64;
                            l390 = 0i32;
                            l391 = 0i64;
                            'blk_76: {
                                'blk_77: loop {
                                    vm.deduct_1(host)?;
                                    l392 = l391;
                                    l393 = l322;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l392, l393, host)?;
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        break 'blk_76;
                                    }
                                    l394 = l391;
                                    l395 = l330;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 33usize, l394, l395, host)?;
                                    'blk_78: {
                                        if s_i32_0 != 0 {
                                            l396 = l391;
                                            l397 = l396;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l326, host)?;
                                            l398 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l397, l398, host)?;
                                            'blk_79: {
                                                if s_i32_0 != 0 {
                                                    l399 = 1i32;
                                                    l400 = l326;
                                                    l401 = l396;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l400, l401, host)?;
                                                    l402 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l403 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l403, 0u32, l399)?;
                                                    ops::i32_store8(vm, 0, l403, 1u32, l402)?;
                                                    s_i32_0 = l403;
                                                } else {
                                                    l404 = 0i32;
                                                    l405 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l406 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l406, 0u32, l404)?;
                                                    ops::i32_store8(vm, 0, l406, 1u32, l405)?;
                                                    s_i32_0 = l406;
                                                }
                                            }
                                            l407 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l407, 0u32)?;
                                            'blk_80: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l407, 1u32)?;
                                                    l408 = s_i32_0;
                                                    s_i32_0 = l408;
                                                } else {
                                                    s_i32_0 = 1i32;
                                                }
                                            }
                                            l409 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l409, host)?;
                                            'blk_81: {
                                                if s_i32_0 != 0 {
                                                    l410 = l391;
                                                    l411 = l410;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l323, host)?;
                                                    l412 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l411, l412, host)?;
                                                    'blk_82: {
                                                        if s_i32_0 != 0 {
                                                            l413 = 1i32;
                                                            l414 = l323;
                                                            l415 = l410;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 31usize, l414, l415, host)?;
                                                            l416 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l417 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l417, 0u32, l413)?;
                                                            ops::i32_store(vm, 0, l417, 4u32, l416)?;
                                                            s_i32_0 = l417;
                                                        } else {
                                                            l418 = 0i32;
                                                            l419 = 0i32;
                                                            l420 = 0i32;
                                                            l421 = 0i32;
                                                            l422 = 0i32;
                                                            l423 = 0i64;
                                                            l424 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l425 = s_i32_0;
                                                            ops::i64_store(vm, 0, l425, 0u32, l423)?;
                                                            ops::i64_store(vm, 0, l425, 8u32, l424)?;
                                                            l426 = l425;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l427 = s_i32_0;
                                                            ops::i32_store(vm, 0, l427, 0u32, ops::i32_add(l427, 16i32))?;
                                                            ops::i32_store(vm, 0, l427, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l427, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l427, 12u32, 1i32)?;
                                                            l428 = l427;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l429 = s_i32_0;
                                                            ops::i32_store(vm, 0, l429, 0u32, ops::i32_add(l429, 16i32))?;
                                                            ops::i32_store(vm, 0, l429, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l429, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l429, 12u32, 1i32)?;
                                                            l430 = l429;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l431 = s_i32_0;
                                                            ops::i32_store(vm, 0, l431, 0u32, ops::i32_add(l431, 16i32))?;
                                                            ops::i32_store(vm, 0, l431, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l431, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l431, 12u32, 1i32)?;
                                                            l432 = l431;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l433 = s_i32_0;
                                                            ops::i32_store(vm, 0, l433, 0u32, ops::i32_add(l433, 16i32))?;
                                                            ops::i32_store(vm, 0, l433, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l433, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l433, 12u32, 1i32)?;
                                                            l434 = l433;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l435 = s_i32_0;
                                                            ops::i32_store(vm, 0, l435, 0u32, ops::i32_add(l435, 16i32))?;
                                                            ops::i32_store(vm, 0, l435, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l435, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l435, 12u32, 1i32)?;
                                                            l436 = l435;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l437 = s_i32_0;
                                                            ops::i32_store(vm, 0, l437, 0u32, ops::i32_add(l437, 16i32))?;
                                                            ops::i32_store(vm, 0, l437, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l437, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l437, 12u32, 1i32)?;
                                                            l438 = l437;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                                            l439 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l439, 0u32, l419)?;
                                                            ops::i32_store8(vm, 0, l439, 1u32, l420)?;
                                                            ops::i32_store8(vm, 0, l439, 2u32, l421)?;
                                                            ops::i32_store8(vm, 0, l439, 3u32, l422)?;
                                                            ops::i32_store(vm, 0, l439, 4u32, l426)?;
                                                            ops::i32_store(vm, 0, l439, 8u32, l428)?;
                                                            ops::i32_store(vm, 0, l439, 12u32, l430)?;
                                                            ops::i32_store(vm, 0, l439, 16u32, l432)?;
                                                            ops::i32_store(vm, 0, l439, 20u32, l434)?;
                                                            ops::i32_store(vm, 0, l439, 24u32, l436)?;
                                                            ops::i32_store(vm, 0, l439, 28u32, l438)?;
                                                            l440 = l439;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l441 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l441, 0u32, l418)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store(vm, 0, l441, 4u32, l440)?;
                                                            s_i32_0 = l441;
                                                        }
                                                    }
                                                    l442 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l442, 0u32)?;
                                                    'blk_83: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l442, 4u32)?;
                                                            l443 = s_i32_0;
                                                            s_i32_0 = l443;
                                                        } else {
                                                            break 'blk_76;
                                                        }
                                                    }
                                                    l444 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l444, 24u32)?;
                                                    l445 = s_i32_0;
                                                    l446 = l387;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l445, l446, host)?;
                                                    'blk_84: {
                                                        if s_i32_0 != 0 {
                                                            l447 = l388;
                                                            l448 = 1i64;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l447, l448, host)?;
                                                            l388 = s_i64_0;
                                                            l389 = l391;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l449 = l391;
                                    l450 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l449, l450, host)?;
                                    l391 = s_i64_0;
                                    continue 'blk_77;
                                    break 'blk_77;
                                }
                            }
                            l451 = l10;
                            s_i32_0 = ops::i32_load(vm, 0, l451, 0u32)?;
                            l452 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l451, 4u32)?;
                            l453 = s_i32_0;
                            l454 = 0i32;
                            'blk_85: {
                                'blk_86: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l454, l453) != 0 {
                                        break 'blk_85;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l452, ops::i32_mul(l454, 4i32)), 0u32)?;
                                    l455 = s_i32_0;
                                    'blk_87: {
                                        s_i32_0 = ops::i32_load(vm, 0, l455, 24u32)?;
                                        l456 = s_i32_0;
                                        l457 = l387;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l456, l457, host)?;
                                        'blk_88: {
                                            if s_i32_0 != 0 {
                                                l458 = l388;
                                                l459 = 1i64;
                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l458, l459, host)?;
                                                l388 = s_i64_0;
                                                l390 = 1i32;
                                            } else {
                                            }
                                        }
                                    }
                                    l454 = ops::i32_add(l454, 1i32);
                                    continue 'blk_86;
                                    break 'blk_86;
                                }
                            }
                            l460 = l388;
                            l461 = 1i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 34usize, l460, l461, host)?;
                            'blk_89: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l390, host)?;
                                    'blk_90: {
                                        if s_i32_0 != 0 {
                                            l462 = l389;
                                            l463 = -1i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 33usize, l462, l463, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_91: {
                                if s_i32_0 != 0 {
                                    l464 = l389;
                                    l465 = l464;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l323, host)?;
                                    l466 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l465, l466, host)?;
                                    'blk_92: {
                                        if s_i32_0 != 0 {
                                            l467 = 1i32;
                                            l468 = l323;
                                            l469 = l464;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 31usize, l468, l469, host)?;
                                            l470 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l471 = s_i32_0;
                                            ops::i32_store8(vm, 0, l471, 0u32, l467)?;
                                            ops::i32_store(vm, 0, l471, 4u32, l470)?;
                                            s_i32_0 = l471;
                                        } else {
                                            l472 = 0i32;
                                            l473 = 0i32;
                                            l474 = 0i32;
                                            l475 = 0i32;
                                            l476 = 0i32;
                                            l477 = 0i64;
                                            l478 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l479 = s_i32_0;
                                            ops::i64_store(vm, 0, l479, 0u32, l477)?;
                                            ops::i64_store(vm, 0, l479, 8u32, l478)?;
                                            l480 = l479;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l481 = s_i32_0;
                                            ops::i32_store(vm, 0, l481, 0u32, ops::i32_add(l481, 16i32))?;
                                            ops::i32_store(vm, 0, l481, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l481, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l481, 12u32, 1i32)?;
                                            l482 = l481;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l483 = s_i32_0;
                                            ops::i32_store(vm, 0, l483, 0u32, ops::i32_add(l483, 16i32))?;
                                            ops::i32_store(vm, 0, l483, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l483, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l483, 12u32, 1i32)?;
                                            l484 = l483;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l485 = s_i32_0;
                                            ops::i32_store(vm, 0, l485, 0u32, ops::i32_add(l485, 16i32))?;
                                            ops::i32_store(vm, 0, l485, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l485, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l485, 12u32, 1i32)?;
                                            l486 = l485;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l487 = s_i32_0;
                                            ops::i32_store(vm, 0, l487, 0u32, ops::i32_add(l487, 16i32))?;
                                            ops::i32_store(vm, 0, l487, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l487, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l487, 12u32, 1i32)?;
                                            l488 = l487;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l489 = s_i32_0;
                                            ops::i32_store(vm, 0, l489, 0u32, ops::i32_add(l489, 16i32))?;
                                            ops::i32_store(vm, 0, l489, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l489, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l489, 12u32, 1i32)?;
                                            l490 = l489;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l491 = s_i32_0;
                                            ops::i32_store(vm, 0, l491, 0u32, ops::i32_add(l491, 16i32))?;
                                            ops::i32_store(vm, 0, l491, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l491, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l491, 12u32, 1i32)?;
                                            l492 = l491;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                            l493 = s_i32_0;
                                            ops::i32_store8(vm, 0, l493, 0u32, l473)?;
                                            ops::i32_store8(vm, 0, l493, 1u32, l474)?;
                                            ops::i32_store8(vm, 0, l493, 2u32, l475)?;
                                            ops::i32_store8(vm, 0, l493, 3u32, l476)?;
                                            ops::i32_store(vm, 0, l493, 4u32, l480)?;
                                            ops::i32_store(vm, 0, l493, 8u32, l482)?;
                                            ops::i32_store(vm, 0, l493, 12u32, l484)?;
                                            ops::i32_store(vm, 0, l493, 16u32, l486)?;
                                            ops::i32_store(vm, 0, l493, 20u32, l488)?;
                                            ops::i32_store(vm, 0, l493, 24u32, l490)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l493, 28u32, l492)?;
                                            l494 = l493;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l495 = s_i32_0;
                                            ops::i32_store8(vm, 0, l495, 0u32, l472)?;
                                            ops::i32_store(vm, 0, l495, 4u32, l494)?;
                                            s_i32_0 = l495;
                                        }
                                    }
                                    l496 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l496, 0u32)?;
                                    'blk_93: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l496, 4u32)?;
                                            l497 = s_i32_0;
                                            s_i32_0 = l497;
                                        } else {
                                            break 'blk_67;
                                        }
                                    }
                                    l498 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l498, 0u32)?;
                                    l499 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l381, 0u32)?;
                                    l500 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l499, l500, host)?;
                                    'blk_94: {
                                        if s_i32_0 != 0 {
                                            l501 = l11;
                                            l502 = l387;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l502, host)?;
                                            l503 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l501, l503, host)?;
                                            l504 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l504, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l504, 4u32)?;
                                            l505 = s_i32_0;
                                            l506 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l505, l506, host)?;
                                            'blk_95: {
                                                if s_i32_0 != 0 {
                                                    l507 = l11;
                                                    l508 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l504, 8u32)?;
                                                    l509 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l510 = s_i32_0;
                                                    ops::i32_store(vm, 0, l510, 0u32, l507)?;
                                                    ops::i32_store8(vm, 0, l510, 4u32, l508)?;
                                                    ops::i32_store(vm, 0, l510, 8u32, l509)?;
                                                    l511 = l510;
                                                    return Ok(l511);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l504, 4u32)?;
                                            l512 = s_i32_0;
                                            l513 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l512, l513, host)?;
                                            'blk_96: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l504, 8u32)?;
                                                    l514 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 36usize, l514, host)?;
                                                    l515 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l515, host)?;
                                                    l516 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l498, 28u32)?;
                                                    l517 = s_i32_0;
                                                    l518 = l516;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 38usize, l517, l518, host)?;
                                                    l519 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l498, 20u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, s_i32_0, host)?;
                                                    l521 = s_i64_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l381, 20u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, s_i32_0, host)?;
                                                    l522 = s_i64_0;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l521, l522, host)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                                    l520 = s_i32_0;
                                                    l523 = l520;
                                                    s_i32_0 = ops::i32_load(vm, 0, l498, 20u32)?;
                                                    l524 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l523, l524, host)?;
                                                    l525 = l520;
                                                    s_i32_0 = ops::i32_load(vm, 0, l381, 20u32)?;
                                                    l526 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l525, l526, host)?;
                                                    s_i32_0 = ops::i32_load(vm, 0, l498, 24u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, s_i32_0, host)?;
                                                    l528 = s_i64_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l381, 24u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, s_i32_0, host)?;
                                                    l529 = s_i64_0;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l528, l529, host)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                                    l527 = s_i32_0;
                                                    l530 = l527;
                                                    s_i32_0 = ops::i32_load(vm, 0, l498, 24u32)?;
                                                    l531 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l530, l531, host)?;
                                                    l532 = l527;
                                                    s_i32_0 = ops::i32_load(vm, 0, l381, 24u32)?;
                                                    l533 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l532, l533, host)?;
                                                    l534 = l498;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l520, host)?;
                                                    vm.deduct_1(host)?;
                                                    l535 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                                    l536 = s_i32_0;
                                                    vm.memory_copy(0, 0, l536, l534, 32i32, host)?;
                                                    ops::i32_store(vm, 0, l536, 20u32, l535)?;
                                                    l537 = l536;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l527, host)?;
                                                    l538 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                                    l539 = s_i32_0;
                                                    vm.memory_copy(0, 0, l539, l537, 32i32, host)?;
                                                    ops::i32_store(vm, 0, l539, 24u32, l538)?;
                                                    l540 = l539;
                                                    l541 = l519;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                                    l542 = s_i32_0;
                                                    vm.memory_copy(0, 0, l542, l540, 32i32, host)?;
                                                    ops::i32_store(vm, 0, l542, 28u32, l541)?;
                                                    l543 = l542;
                                                    l544 = l389;
                                                    l545 = l543;
                                                    l546 = l544;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l323, host)?;
                                                    l547 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l546, l547, host)?;
                                                    'blk_97: {
                                                        if s_i32_0 != 0 {
                                                            l548 = l323;
                                                            l549 = l544;
                                                            l550 = l545;
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 39usize, l548, l549, l550, host)?;
                                                            l551 = 1i32;
                                                            l552 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l553 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l553, 0u32, l551)?;
                                                            ops::i32_store8(vm, 0, l553, 1u32, l552)?;
                                                            s_i32_0 = l553;
                                                        } else {
                                                            l554 = 0i32;
                                                            l555 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l556 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l556, 0u32, l554)?;
                                                            ops::i32_store8(vm, 0, l556, 1u32, l555)?;
                                                            s_i32_0 = l556;
                                                        }
                                                    }
                                                    l557 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l557, 0u32)?;
                                                    'blk_98: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l557, 1u32)?;
                                                            l558 = s_i32_0;
                                                        }
                                                    }
                                                    l559 = l330;
                                                    l560 = 1i32;
                                                    l561 = l559;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l326, host)?;
                                                    l562 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l561, l562, host)?;
                                                    'blk_99: {
                                                        if s_i32_0 != 0 {
                                                            l563 = l326;
                                                            l564 = l559;
                                                            l565 = l560;
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l563, l564, l565, host)?;
                                                            l566 = 1i32;
                                                            l567 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l568 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l568, 0u32, l566)?;
                                                            ops::i32_store8(vm, 0, l568, 1u32, l567)?;
                                                            s_i32_0 = l568;
                                                        } else {
                                                            l569 = 0i32;
                                                            l570 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l571 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l571, 0u32, l569)?;
                                                            ops::i32_store8(vm, 0, l571, 1u32, l570)?;
                                                            s_i32_0 = l571;
                                                        }
                                                    }
                                                    l572 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l572, 0u32)?;
                                                    'blk_100: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l572, 1u32)?;
                                                            l573 = s_i32_0;
                                                        }
                                                    }
                                                    l329 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l574 = l330;
                    l575 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l574, l575, host)?;
                    l330 = s_i64_0;
                    continue 'blk_68;
                    break 'blk_68;
                }
            }
            continue 'blk_66;
            break 'blk_66;
        }
    }
    l576 = 0i64;
    'blk_101: {
        'blk_102: loop {
            vm.deduct_1(host)?;
            l577 = l576;
            l578 = l322;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l577, l578, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_101;
            }
            l579 = l576;
            l580 = l579;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l326, host)?;
            l581 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l580, l581, host)?;
            'blk_103: {
                if s_i32_0 != 0 {
                    l582 = 1i32;
                    l583 = l326;
                    l584 = l579;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l583, l584, host)?;
                    l585 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l586 = s_i32_0;
                    ops::i32_store8(vm, 0, l586, 0u32, l582)?;
                    ops::i32_store8(vm, 0, l586, 1u32, l585)?;
                    s_i32_0 = l586;
                } else {
                    l587 = 0i32;
                    l588 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l589 = s_i32_0;
                    ops::i32_store8(vm, 0, l589, 0u32, l587)?;
                    ops::i32_store8(vm, 0, l589, 1u32, l588)?;
                    s_i32_0 = l589;
                }
            }
            l590 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l590, 0u32)?;
            'blk_104: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l590, 1u32)?;
                    l591 = s_i32_0;
                    s_i32_0 = l591;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l592 = s_i32_0;
            l593 = l576;
            l594 = l593;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l323, host)?;
            l595 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l594, l595, host)?;
            'blk_105: {
                if s_i32_0 != 0 {
                    l596 = 1i32;
                    l597 = l323;
                    l598 = l593;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 31usize, l597, l598, host)?;
                    l599 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l600 = s_i32_0;
                    ops::i32_store8(vm, 0, l600, 0u32, l596)?;
                    ops::i32_store(vm, 0, l600, 4u32, l599)?;
                    s_i32_0 = l600;
                } else {
                    l601 = 0i32;
                    l602 = 0i32;
                    l603 = 0i32;
                    l604 = 0i32;
                    l605 = 0i32;
                    l606 = 0i64;
                    l607 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l608 = s_i32_0;
                    ops::i64_store(vm, 0, l608, 0u32, l606)?;
                    ops::i64_store(vm, 0, l608, 8u32, l607)?;
                    l609 = l608;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l610 = s_i32_0;
                    ops::i32_store(vm, 0, l610, 0u32, ops::i32_add(l610, 16i32))?;
                    ops::i32_store(vm, 0, l610, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l610, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l610, 12u32, 1i32)?;
                    l611 = l610;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l612 = s_i32_0;
                    ops::i32_store(vm, 0, l612, 0u32, ops::i32_add(l612, 16i32))?;
                    ops::i32_store(vm, 0, l612, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l612, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l612, 12u32, 1i32)?;
                    l613 = l612;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l614 = s_i32_0;
                    ops::i32_store(vm, 0, l614, 0u32, ops::i32_add(l614, 16i32))?;
                    ops::i32_store(vm, 0, l614, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l614, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l614, 12u32, 1i32)?;
                    l615 = l614;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l616 = s_i32_0;
                    ops::i32_store(vm, 0, l616, 0u32, ops::i32_add(l616, 16i32))?;
                    ops::i32_store(vm, 0, l616, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l616, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l616, 12u32, 1i32)?;
                    l617 = l616;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l618 = s_i32_0;
                    ops::i32_store(vm, 0, l618, 0u32, ops::i32_add(l618, 16i32))?;
                    ops::i32_store(vm, 0, l618, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l618, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l618, 12u32, 1i32)?;
                    l619 = l618;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l620 = s_i32_0;
                    ops::i32_store(vm, 0, l620, 0u32, ops::i32_add(l620, 16i32))?;
                    ops::i32_store(vm, 0, l620, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l620, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l620, 12u32, 1i32)?;
                    l621 = l620;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                    l622 = s_i32_0;
                    ops::i32_store8(vm, 0, l622, 0u32, l602)?;
                    ops::i32_store8(vm, 0, l622, 1u32, l603)?;
                    ops::i32_store8(vm, 0, l622, 2u32, l604)?;
                    ops::i32_store8(vm, 0, l622, 3u32, l605)?;
                    ops::i32_store(vm, 0, l622, 4u32, l609)?;
                    ops::i32_store(vm, 0, l622, 8u32, l611)?;
                    ops::i32_store(vm, 0, l622, 12u32, l613)?;
                    ops::i32_store(vm, 0, l622, 16u32, l615)?;
                    ops::i32_store(vm, 0, l622, 20u32, l617)?;
                    ops::i32_store(vm, 0, l622, 24u32, l619)?;
                    ops::i32_store(vm, 0, l622, 28u32, l621)?;
                    l623 = l622;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l624 = s_i32_0;
                    ops::i32_store8(vm, 0, l624, 0u32, l601)?;
                    ops::i32_store(vm, 0, l624, 4u32, l623)?;
                    s_i32_0 = l624;
                }
            }
            l625 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l625, 0u32)?;
            'blk_106: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l625, 4u32)?;
                    l626 = s_i32_0;
                    s_i32_0 = l626;
                } else {
                    break 'blk_101;
                }
            }
            vm.deduct_1(host)?;
            l627 = s_i32_0;
            'blk_107: {
                if l592 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l627, 4u32)?;
                    l628 = s_i32_0;
                    l629 = 0i64;
                    l630 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l631 = s_i32_0;
                    ops::i64_store(vm, 0, l631, 0u32, l629)?;
                    ops::i64_store(vm, 0, l631, 8u32, l630)?;
                    l632 = l631;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l628, l632, host)?;
                    'blk_108: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l627, 2u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            'blk_109: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l627, 3u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_110: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l627, 4u32)?;
                    l633 = s_i32_0;
                    l634 = l11;
                    l635 = l633;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l635, host)?;
                    l636 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l634, l636, host)?;
                    l637 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l637, 0u32)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l637, 4u32)?;
                    l638 = s_i32_0;
                    l639 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l638, l639, host)?;
                    'blk_111: {
                        if s_i32_0 != 0 {
                            l640 = l11;
                            l641 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l637, 8u32)?;
                            l642 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l643 = s_i32_0;
                            ops::i32_store(vm, 0, l643, 0u32, l640)?;
                            ops::i32_store8(vm, 0, l643, 4u32, l641)?;
                            ops::i32_store(vm, 0, l643, 8u32, l642)?;
                            l644 = l643;
                            return Ok(l644);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l637, 4u32)?;
                    l645 = s_i32_0;
                    l646 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l645, l646, host)?;
                    'blk_112: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l637, 8u32)?;
                            l647 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 36usize, l647, host)?;
                            l648 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l648, host)?;
                            l649 = s_i32_0;
                            l650 = l649;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l650, host)?;
                            l651 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l627, 0u32)?;
                            l652 = s_i32_0;
                            l653 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l627, 12u32)?;
                            l654 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l655 = s_i32_0;
                            ops::i32_store(vm, 0, l655, 0u32, ops::i32_add(l655, 16i32))?;
                            ops::i32_store(vm, 0, l655, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l655, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l655, 12u32, 1i32)?;
                            l656 = l655;
                            l657 = l651;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l652, l653, l654, l656, l657, host)?;
                            l658 = s_i32_0;
                            l659 = l576;
                            l660 = l627;
                            l661 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                            l662 = s_i32_0;
                            vm.memory_copy(0, 0, l662, l660, 32i32, host)?;
                            ops::i32_store8(vm, 0, l662, 2u32, l661)?;
                            l663 = l662;
                            l664 = l658;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                            l665 = s_i32_0;
                            vm.memory_copy(0, 0, l665, l663, 32i32, host)?;
                            ops::i32_store(vm, 0, l665, 28u32, l664)?;
                            l666 = l665;
                            l667 = l659;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l323, host)?;
                            l668 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l667, l668, host)?;
                            'blk_113: {
                                if s_i32_0 != 0 {
                                    l669 = l323;
                                    l670 = l659;
                                    l671 = l666;
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 39usize, l669, l670, l671, host)?;
                                    l672 = 1i32;
                                    l673 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l674 = s_i32_0;
                                    ops::i32_store8(vm, 0, l674, 0u32, l672)?;
                                    ops::i32_store8(vm, 0, l674, 1u32, l673)?;
                                    s_i32_0 = l674;
                                } else {
                                    l675 = 0i32;
                                    l676 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l677 = s_i32_0;
                                    ops::i32_store8(vm, 0, l677, 0u32, l675)?;
                                    ops::i32_store8(vm, 0, l677, 1u32, l676)?;
                                    s_i32_0 = l677;
                                }
                            }
                            l678 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l678, 0u32)?;
                            'blk_114: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l678, 1u32)?;
                                    l679 = s_i32_0;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l680 = l576;
            l681 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l680, l681, host)?;
            l576 = s_i64_0;
            continue 'blk_102;
            break 'blk_102;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, l322, host)?;
    l682 = s_i32_0;
    l683 = 0i64;
    'blk_115: {
        'blk_116: loop {
            vm.deduct_1(host)?;
            l684 = l683;
            l685 = l322;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l684, l685, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_115;
            }
            l686 = l683;
            l687 = l686;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l326, host)?;
            l688 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l687, l688, host)?;
            'blk_117: {
                if s_i32_0 != 0 {
                    l689 = 1i32;
                    l690 = l326;
                    l691 = l686;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l690, l691, host)?;
                    l692 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l693 = s_i32_0;
                    ops::i32_store8(vm, 0, l693, 0u32, l689)?;
                    ops::i32_store8(vm, 0, l693, 1u32, l692)?;
                    s_i32_0 = l693;
                } else {
                    l694 = 0i32;
                    l695 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l696 = s_i32_0;
                    ops::i32_store8(vm, 0, l696, 0u32, l694)?;
                    ops::i32_store8(vm, 0, l696, 1u32, l695)?;
                    s_i32_0 = l696;
                }
            }
            l697 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l697, 0u32)?;
            'blk_118: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l697, 1u32)?;
                    l698 = s_i32_0;
                    s_i32_0 = l698;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l699 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l699, host)?;
            'blk_119: {
                if s_i32_0 != 0 {
                    l700 = l683;
                    l701 = l700;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l323, host)?;
                    l702 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l701, l702, host)?;
                    'blk_120: {
                        if s_i32_0 != 0 {
                            l703 = 1i32;
                            l704 = l323;
                            l705 = l700;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 31usize, l704, l705, host)?;
                            l706 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l707 = s_i32_0;
                            ops::i32_store8(vm, 0, l707, 0u32, l703)?;
                            ops::i32_store(vm, 0, l707, 4u32, l706)?;
                            s_i32_0 = l707;
                        } else {
                            l708 = 0i32;
                            l709 = 0i32;
                            l710 = 0i32;
                            l711 = 0i32;
                            l712 = 0i32;
                            l713 = 0i64;
                            l714 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l715 = s_i32_0;
                            ops::i64_store(vm, 0, l715, 0u32, l713)?;
                            ops::i64_store(vm, 0, l715, 8u32, l714)?;
                            l716 = l715;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l717 = s_i32_0;
                            ops::i32_store(vm, 0, l717, 0u32, ops::i32_add(l717, 16i32))?;
                            ops::i32_store(vm, 0, l717, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l717, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l717, 12u32, 1i32)?;
                            l718 = l717;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l719 = s_i32_0;
                            ops::i32_store(vm, 0, l719, 0u32, ops::i32_add(l719, 16i32))?;
                            ops::i32_store(vm, 0, l719, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l719, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l719, 12u32, 1i32)?;
                            l720 = l719;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l721 = s_i32_0;
                            ops::i32_store(vm, 0, l721, 0u32, ops::i32_add(l721, 16i32))?;
                            ops::i32_store(vm, 0, l721, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l721, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l721, 12u32, 1i32)?;
                            l722 = l721;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l723 = s_i32_0;
                            ops::i32_store(vm, 0, l723, 0u32, ops::i32_add(l723, 16i32))?;
                            ops::i32_store(vm, 0, l723, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l723, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l723, 12u32, 1i32)?;
                            l724 = l723;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l725 = s_i32_0;
                            ops::i32_store(vm, 0, l725, 0u32, ops::i32_add(l725, 16i32))?;
                            ops::i32_store(vm, 0, l725, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l725, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l725, 12u32, 1i32)?;
                            l726 = l725;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l727 = s_i32_0;
                            ops::i32_store(vm, 0, l727, 0u32, ops::i32_add(l727, 16i32))?;
                            ops::i32_store(vm, 0, l727, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l727, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l727, 12u32, 1i32)?;
                            l728 = l727;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                            l729 = s_i32_0;
                            ops::i32_store8(vm, 0, l729, 0u32, l709)?;
                            ops::i32_store8(vm, 0, l729, 1u32, l710)?;
                            ops::i32_store8(vm, 0, l729, 2u32, l711)?;
                            ops::i32_store8(vm, 0, l729, 3u32, l712)?;
                            ops::i32_store(vm, 0, l729, 4u32, l716)?;
                            ops::i32_store(vm, 0, l729, 8u32, l718)?;
                            ops::i32_store(vm, 0, l729, 12u32, l720)?;
                            ops::i32_store(vm, 0, l729, 16u32, l722)?;
                            ops::i32_store(vm, 0, l729, 20u32, l724)?;
                            ops::i32_store(vm, 0, l729, 24u32, l726)?;
                            ops::i32_store(vm, 0, l729, 28u32, l728)?;
                            l730 = l729;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l731 = s_i32_0;
                            ops::i32_store8(vm, 0, l731, 0u32, l708)?;
                            ops::i32_store(vm, 0, l731, 4u32, l730)?;
                            s_i32_0 = l731;
                        }
                    }
                    l732 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l732, 0u32)?;
                    'blk_121: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l732, 4u32)?;
                            vm.deduct_1(host)?;
                            l733 = s_i32_0;
                            l734 = l682;
                            l735 = l733;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l734, l735, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
            l736 = l683;
            vm.deduct_1(host)?;
            l737 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l736, l737, host)?;
            l683 = s_i64_0;
            continue 'blk_116;
            break 'blk_116;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l682, host)?;
    l738 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l738, host)?;
    l739 = s_i64_0;
    l741 = 0i32;
    l742 = l739;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 28usize, l741, l742, host)?;
    l740 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l1, host)?;
    l744 = s_i64_0;
    l745 = 1024i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l744, l745, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
    l743 = s_i32_0;
    l746 = 0i64;
    'blk_122: {
        'blk_123: loop {
            vm.deduct_1(host)?;
            l747 = l746;
            l748 = l739;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l747, l748, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_122;
            }
            l749 = -1i64;
            l750 = 0i64;
            'blk_124: {
                'blk_125: loop {
                    vm.deduct_1(host)?;
                    l751 = l750;
                    l752 = l739;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l751, l752, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_124;
                    }
                    l753 = l750;
                    l754 = l753;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l740, host)?;
                    l755 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l754, l755, host)?;
                    'blk_126: {
                        if s_i32_0 != 0 {
                            l756 = 1i32;
                            l757 = l740;
                            l758 = l753;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l757, l758, host)?;
                            l759 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l760 = s_i32_0;
                            ops::i32_store8(vm, 0, l760, 0u32, l756)?;
                            ops::i32_store8(vm, 0, l760, 1u32, l759)?;
                            s_i32_0 = l760;
                        } else {
                            l761 = 0i32;
                            l762 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l763 = s_i32_0;
                            ops::i32_store8(vm, 0, l763, 0u32, l761)?;
                            ops::i32_store8(vm, 0, l763, 1u32, l762)?;
                            s_i32_0 = l763;
                        }
                    }
                    l764 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l764, 0u32)?;
                    'blk_127: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l764, 1u32)?;
                            l765 = s_i32_0;
                            s_i32_0 = l765;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l766 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l766, host)?;
                    'blk_128: {
                        if s_i32_0 != 0 {
                            l767 = l738;
                            l768 = l750;
                            l769 = l768;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l767, host)?;
                            l770 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l769, l770, host)?;
                            'blk_129: {
                                if s_i32_0 != 0 {
                                    l771 = 1i32;
                                    l772 = l767;
                                    l773 = l768;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l772, l773, host)?;
                                    l774 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l775 = s_i32_0;
                                    ops::i32_store8(vm, 0, l775, 0u32, l771)?;
                                    ops::i32_store(vm, 0, l775, 4u32, l774)?;
                                    s_i32_0 = l775;
                                } else {
                                    l776 = 0i32;
                                    l777 = 0i32;
                                    l778 = 0i32;
                                    l779 = 0i32;
                                    l780 = 0i32;
                                    l781 = 0i64;
                                    l782 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l783 = s_i32_0;
                                    ops::i64_store(vm, 0, l783, 0u32, l781)?;
                                    ops::i64_store(vm, 0, l783, 8u32, l782)?;
                                    l784 = l783;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l785 = s_i32_0;
                                    ops::i32_store(vm, 0, l785, 0u32, ops::i32_add(l785, 16i32))?;
                                    ops::i32_store(vm, 0, l785, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l785, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l785, 12u32, 1i32)?;
                                    l786 = l785;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l787 = s_i32_0;
                                    ops::i32_store(vm, 0, l787, 0u32, ops::i32_add(l787, 16i32))?;
                                    ops::i32_store(vm, 0, l787, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l787, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l787, 12u32, 1i32)?;
                                    l788 = l787;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l789 = s_i32_0;
                                    ops::i32_store(vm, 0, l789, 0u32, ops::i32_add(l789, 16i32))?;
                                    ops::i32_store(vm, 0, l789, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l789, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l789, 12u32, 1i32)?;
                                    l790 = l789;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l791 = s_i32_0;
                                    ops::i32_store(vm, 0, l791, 0u32, ops::i32_add(l791, 16i32))?;
                                    ops::i32_store(vm, 0, l791, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l791, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l791, 12u32, 1i32)?;
                                    l792 = l791;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l793 = s_i32_0;
                                    ops::i32_store(vm, 0, l793, 0u32, ops::i32_add(l793, 16i32))?;
                                    ops::i32_store(vm, 0, l793, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l793, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l793, 12u32, 1i32)?;
                                    l794 = l793;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l795 = s_i32_0;
                                    ops::i32_store(vm, 0, l795, 0u32, ops::i32_add(l795, 16i32))?;
                                    ops::i32_store(vm, 0, l795, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l795, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l795, 12u32, 1i32)?;
                                    l796 = l795;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                    l797 = s_i32_0;
                                    ops::i32_store8(vm, 0, l797, 0u32, l777)?;
                                    ops::i32_store8(vm, 0, l797, 1u32, l778)?;
                                    ops::i32_store8(vm, 0, l797, 2u32, l779)?;
                                    ops::i32_store8(vm, 0, l797, 3u32, l780)?;
                                    ops::i32_store(vm, 0, l797, 4u32, l784)?;
                                    ops::i32_store(vm, 0, l797, 8u32, l786)?;
                                    ops::i32_store(vm, 0, l797, 12u32, l788)?;
                                    ops::i32_store(vm, 0, l797, 16u32, l790)?;
                                    ops::i32_store(vm, 0, l797, 20u32, l792)?;
                                    ops::i32_store(vm, 0, l797, 24u32, l794)?;
                                    ops::i32_store(vm, 0, l797, 28u32, l796)?;
                                    l798 = l797;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l799 = s_i32_0;
                                    ops::i32_store8(vm, 0, l799, 0u32, l776)?;
                                    ops::i32_store(vm, 0, l799, 4u32, l798)?;
                                    s_i32_0 = l799;
                                }
                            }
                            l800 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l800, 0u32)?;
                            'blk_130: {
                                if s_i32_0 != 0 {
                                    vm.deduct_1(host)?;
                                    s_i32_0 = ops::i32_load(vm, 0, l800, 4u32)?;
                                    l801 = s_i32_0;
                                    s_i32_0 = l801;
                                } else {
                                    vm.deduct_1(host)?;
                                    break 'blk_124;
                                }
                            }
                            l802 = s_i32_0;
                            l803 = 1i32;
                            l804 = 0i64;
                            'blk_131: {
                                'blk_132: loop {
                                    vm.deduct_1(host)?;
                                    l805 = l804;
                                    l806 = l739;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l805, l806, host)?;
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        break 'blk_131;
                                    }
                                    l807 = l804;
                                    l808 = l750;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 33usize, l807, l808, host)?;
                                    'blk_133: {
                                        if s_i32_0 != 0 {
                                            l809 = l804;
                                            l810 = l809;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l740, host)?;
                                            l811 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l810, l811, host)?;
                                            'blk_134: {
                                                if s_i32_0 != 0 {
                                                    l812 = 1i32;
                                                    l813 = l740;
                                                    l814 = l809;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l813, l814, host)?;
                                                    l815 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l816 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l816, 0u32, l812)?;
                                                    ops::i32_store8(vm, 0, l816, 1u32, l815)?;
                                                    s_i32_0 = l816;
                                                } else {
                                                    l817 = 0i32;
                                                    l818 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l819 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l819, 0u32, l817)?;
                                                    ops::i32_store8(vm, 0, l819, 1u32, l818)?;
                                                    s_i32_0 = l819;
                                                }
                                            }
                                            l820 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l820, 0u32)?;
                                            'blk_135: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l820, 1u32)?;
                                                    l821 = s_i32_0;
                                                    s_i32_0 = l821;
                                                } else {
                                                    s_i32_0 = 1i32;
                                                }
                                            }
                                            l822 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l822, host)?;
                                            'blk_136: {
                                                if s_i32_0 != 0 {
                                                    l823 = l738;
                                                    l824 = l804;
                                                    l825 = l824;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l823, host)?;
                                                    l826 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l825, l826, host)?;
                                                    'blk_137: {
                                                        if s_i32_0 != 0 {
                                                            l827 = 1i32;
                                                            l828 = l823;
                                                            l829 = l824;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l828, l829, host)?;
                                                            l830 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l831 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l831, 0u32, l827)?;
                                                            ops::i32_store(vm, 0, l831, 4u32, l830)?;
                                                            s_i32_0 = l831;
                                                        } else {
                                                            l832 = 0i32;
                                                            l833 = 0i32;
                                                            l834 = 0i32;
                                                            l835 = 0i32;
                                                            l836 = 0i32;
                                                            l837 = 0i64;
                                                            l838 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l839 = s_i32_0;
                                                            ops::i64_store(vm, 0, l839, 0u32, l837)?;
                                                            ops::i64_store(vm, 0, l839, 8u32, l838)?;
                                                            l840 = l839;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l841 = s_i32_0;
                                                            ops::i32_store(vm, 0, l841, 0u32, ops::i32_add(l841, 16i32))?;
                                                            ops::i32_store(vm, 0, l841, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l841, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l841, 12u32, 1i32)?;
                                                            l842 = l841;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l843 = s_i32_0;
                                                            ops::i32_store(vm, 0, l843, 0u32, ops::i32_add(l843, 16i32))?;
                                                            ops::i32_store(vm, 0, l843, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l843, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l843, 12u32, 1i32)?;
                                                            l844 = l843;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l845 = s_i32_0;
                                                            ops::i32_store(vm, 0, l845, 0u32, ops::i32_add(l845, 16i32))?;
                                                            ops::i32_store(vm, 0, l845, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l845, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l845, 12u32, 1i32)?;
                                                            l846 = l845;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l847 = s_i32_0;
                                                            ops::i32_store(vm, 0, l847, 0u32, ops::i32_add(l847, 16i32))?;
                                                            ops::i32_store(vm, 0, l847, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l847, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l847, 12u32, 1i32)?;
                                                            l848 = l847;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l849 = s_i32_0;
                                                            ops::i32_store(vm, 0, l849, 0u32, ops::i32_add(l849, 16i32))?;
                                                            ops::i32_store(vm, 0, l849, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l849, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l849, 12u32, 1i32)?;
                                                            l850 = l849;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l851 = s_i32_0;
                                                            ops::i32_store(vm, 0, l851, 0u32, ops::i32_add(l851, 16i32))?;
                                                            ops::i32_store(vm, 0, l851, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l851, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l851, 12u32, 1i32)?;
                                                            l852 = l851;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                                            l853 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l853, 0u32, l833)?;
                                                            ops::i32_store8(vm, 0, l853, 1u32, l834)?;
                                                            ops::i32_store8(vm, 0, l853, 2u32, l835)?;
                                                            ops::i32_store8(vm, 0, l853, 3u32, l836)?;
                                                            ops::i32_store(vm, 0, l853, 4u32, l840)?;
                                                            ops::i32_store(vm, 0, l853, 8u32, l842)?;
                                                            ops::i32_store(vm, 0, l853, 12u32, l844)?;
                                                            ops::i32_store(vm, 0, l853, 16u32, l846)?;
                                                            ops::i32_store(vm, 0, l853, 20u32, l848)?;
                                                            ops::i32_store(vm, 0, l853, 24u32, l850)?;
                                                            ops::i32_store(vm, 0, l853, 28u32, l852)?;
                                                            l854 = l853;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l855 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l855, 0u32, l832)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store(vm, 0, l855, 4u32, l854)?;
                                                            s_i32_0 = l855;
                                                        }
                                                    }
                                                    l856 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l856, 0u32)?;
                                                    'blk_138: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l856, 4u32)?;
                                                            l857 = s_i32_0;
                                                            s_i32_0 = l857;
                                                        } else {
                                                            break 'blk_131;
                                                        }
                                                    }
                                                    l858 = s_i32_0;
                                                    l859 = 0i32;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l802, 0u32)?;
                                                    'blk_139: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l858, 0u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                            'blk_140: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l802, 8u32)?;
                                                                    l860 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l858, 8u32)?;
                                                                    l861 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l860, l861, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_141: {
                                                        if s_i32_0 != 0 {
                                                            l859 = 1i32;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l802, 16u32)?;
                                                    l862 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l858, 8u32)?;
                                                    l863 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l862, l863, host)?;
                                                    'blk_142: {
                                                        if s_i32_0 != 0 {
                                                            l859 = 1i32;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l859, host)?;
                                                    'blk_143: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l802, 24u32)?;
                                                            l864 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l864, 0u32)?;
                                                            l865 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l864, 4u32)?;
                                                            l866 = s_i32_0;
                                                            l867 = 0i32;
                                                            'blk_144: {
                                                                'blk_145: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_ge_u(l867, l866) != 0 {
                                                                        break 'blk_144;
                                                                    }
                                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l865, ops::i32_mul(l867, 4i32)), 0u32)?;
                                                                    l868 = s_i32_0;
                                                                    'blk_146: {
                                                                        l869 = l802;
                                                                        l870 = l868;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 43usize, l869, l870, host)?;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                                        'blk_147: {
                                                                            if s_i32_0 != 0 {
                                                                                l871 = l858;
                                                                                l872 = l868;
                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 43usize, l871, l872, host)?;
                                                                            } else {
                                                                                s_i32_0 = 0i32;
                                                                            }
                                                                        }
                                                                        'blk_148: {
                                                                            if s_i32_0 != 0 {
                                                                                l859 = 1i32;
                                                                                break 'blk_144;
                                                                            } else {
                                                                            }
                                                                        }
                                                                    }
                                                                    l867 = ops::i32_add(l867, 1i32);
                                                                    continue 'blk_145;
                                                                    break 'blk_145;
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    'blk_149: {
                                                        if l859 != 0 {
                                                            l803 = 0i32;
                                                            break 'blk_131;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l873 = l804;
                                    l874 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l873, l874, host)?;
                                    l804 = s_i64_0;
                                    continue 'blk_132;
                                    break 'blk_132;
                                }
                            }
                            'blk_150: {
                                if l803 != 0 {
                                    l749 = l750;
                                    break 'blk_124;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l875 = l750;
                    l876 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l875, l876, host)?;
                    l750 = s_i64_0;
                    continue 'blk_125;
                    break 'blk_125;
                }
            }
            l877 = l749;
            l878 = -1i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 34usize, l877, l878, host)?;
            'blk_151: {
                if s_i32_0 != 0 {
                    l879 = 0i64;
                    'blk_152: {
                        'blk_153: loop {
                            vm.deduct_1(host)?;
                            l880 = l879;
                            l881 = l739;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l880, l881, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_152;
                            }
                            l882 = l879;
                            l883 = l882;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l740, host)?;
                            l884 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l883, l884, host)?;
                            'blk_154: {
                                if s_i32_0 != 0 {
                                    l885 = 1i32;
                                    l886 = l740;
                                    l887 = l882;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l886, l887, host)?;
                                    l888 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l889 = s_i32_0;
                                    ops::i32_store8(vm, 0, l889, 0u32, l885)?;
                                    ops::i32_store8(vm, 0, l889, 1u32, l888)?;
                                    s_i32_0 = l889;
                                } else {
                                    l890 = 0i32;
                                    l891 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l892 = s_i32_0;
                                    ops::i32_store8(vm, 0, l892, 0u32, l890)?;
                                    ops::i32_store8(vm, 0, l892, 1u32, l891)?;
                                    s_i32_0 = l892;
                                }
                            }
                            l893 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l893, 0u32)?;
                            'blk_155: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l893, 1u32)?;
                                    l894 = s_i32_0;
                                    s_i32_0 = l894;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l895 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l895, host)?;
                            'blk_156: {
                                if s_i32_0 != 0 {
                                    l749 = l879;
                                    break 'blk_152;
                                } else {
                                }
                            }
                            l896 = l879;
                            l897 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l896, l897, host)?;
                            l879 = s_i64_0;
                            continue 'blk_153;
                            break 'blk_153;
                        }
                    }
                } else {
                }
            }
            l898 = l749;
            l899 = -1i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 34usize, l898, l899, host)?;
            'blk_157: {
                if s_i32_0 != 0 {
                    break 'blk_122;
                } else {
                }
            }
            l900 = l749;
            l901 = 1i32;
            l902 = l900;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 29usize, l740, host)?;
            l903 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l902, l903, host)?;
            'blk_158: {
                if s_i32_0 != 0 {
                    l904 = l740;
                    l905 = l900;
                    l906 = l901;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l904, l905, l906, host)?;
                    l907 = 1i32;
                    l908 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l909 = s_i32_0;
                    ops::i32_store8(vm, 0, l909, 0u32, l907)?;
                    ops::i32_store8(vm, 0, l909, 1u32, l908)?;
                    s_i32_0 = l909;
                } else {
                    l910 = 0i32;
                    l911 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l912 = s_i32_0;
                    ops::i32_store8(vm, 0, l912, 0u32, l910)?;
                    ops::i32_store8(vm, 0, l912, 1u32, l911)?;
                    s_i32_0 = l912;
                }
            }
            l913 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l913, 0u32)?;
            'blk_159: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l913, 1u32)?;
                    l914 = s_i32_0;
                }
            }
            l915 = l738;
            l916 = l749;
            l917 = l916;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l915, host)?;
            l918 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l917, l918, host)?;
            'blk_160: {
                if s_i32_0 != 0 {
                    l919 = 1i32;
                    l920 = l915;
                    l921 = l916;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l920, l921, host)?;
                    l922 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l923 = s_i32_0;
                    ops::i32_store8(vm, 0, l923, 0u32, l919)?;
                    ops::i32_store(vm, 0, l923, 4u32, l922)?;
                    s_i32_0 = l923;
                } else {
                    l924 = 0i32;
                    l925 = 0i32;
                    l926 = 0i32;
                    l927 = 0i32;
                    l928 = 0i32;
                    l929 = 0i64;
                    l930 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l931 = s_i32_0;
                    ops::i64_store(vm, 0, l931, 0u32, l929)?;
                    ops::i64_store(vm, 0, l931, 8u32, l930)?;
                    l932 = l931;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l933 = s_i32_0;
                    ops::i32_store(vm, 0, l933, 0u32, ops::i32_add(l933, 16i32))?;
                    ops::i32_store(vm, 0, l933, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l933, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l933, 12u32, 1i32)?;
                    l934 = l933;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l935 = s_i32_0;
                    ops::i32_store(vm, 0, l935, 0u32, ops::i32_add(l935, 16i32))?;
                    ops::i32_store(vm, 0, l935, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l935, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l935, 12u32, 1i32)?;
                    l936 = l935;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l937 = s_i32_0;
                    ops::i32_store(vm, 0, l937, 0u32, ops::i32_add(l937, 16i32))?;
                    ops::i32_store(vm, 0, l937, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l937, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l937, 12u32, 1i32)?;
                    l938 = l937;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l939 = s_i32_0;
                    ops::i32_store(vm, 0, l939, 0u32, ops::i32_add(l939, 16i32))?;
                    ops::i32_store(vm, 0, l939, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l939, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l939, 12u32, 1i32)?;
                    l940 = l939;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l941 = s_i32_0;
                    ops::i32_store(vm, 0, l941, 0u32, ops::i32_add(l941, 16i32))?;
                    ops::i32_store(vm, 0, l941, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l941, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l941, 12u32, 1i32)?;
                    l942 = l941;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l943 = s_i32_0;
                    ops::i32_store(vm, 0, l943, 0u32, ops::i32_add(l943, 16i32))?;
                    ops::i32_store(vm, 0, l943, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l943, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l943, 12u32, 1i32)?;
                    l944 = l943;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                    l945 = s_i32_0;
                    ops::i32_store8(vm, 0, l945, 0u32, l925)?;
                    ops::i32_store8(vm, 0, l945, 1u32, l926)?;
                    ops::i32_store8(vm, 0, l945, 2u32, l927)?;
                    ops::i32_store8(vm, 0, l945, 3u32, l928)?;
                    ops::i32_store(vm, 0, l945, 4u32, l932)?;
                    ops::i32_store(vm, 0, l945, 8u32, l934)?;
                    ops::i32_store(vm, 0, l945, 12u32, l936)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l945, 16u32, l938)?;
                    ops::i32_store(vm, 0, l945, 20u32, l940)?;
                    ops::i32_store(vm, 0, l945, 24u32, l942)?;
                    ops::i32_store(vm, 0, l945, 28u32, l944)?;
                    l946 = l945;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l947 = s_i32_0;
                    ops::i32_store8(vm, 0, l947, 0u32, l924)?;
                    ops::i32_store(vm, 0, l947, 4u32, l946)?;
                    s_i32_0 = l947;
                }
            }
            l948 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l948, 0u32)?;
            'blk_161: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l948, 4u32)?;
                    l949 = s_i32_0;
                    l950 = l743;
                    s_i32_0 = ops::i32_load(vm, 0, l949, 28u32)?;
                    l951 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l950, l951, host)?;
                } else {
                }
            }
            l952 = l746;
            l953 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l952, l953, host)?;
            l746 = s_i64_0;
            continue 'blk_123;
            break 'blk_123;
        }
    }
    l954 = l743;
    l955 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l954, l955, host)?;
    l956 = l11;
    vm.deduct_1(host)?;
    l957 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l743, host)?;
    l958 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l959 = s_i32_0;
    ops::i32_store(vm, 0, l959, 0u32, l956)?;
    ops::i32_store8(vm, 0, l959, 4u32, l957)?;
    ops::i32_store(vm, 0, l959, 8u32, l958)?;
    l960 = l959;
    return Ok(l960);
    }

    #[inline(never)]
    pub fn f_130871e660ce(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i64 = 0i64;
    let mut l242: i64 = 0i64;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i64 = 0i64;
    let mut l254: i64 = 0i64;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i64 = 0i64;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i64 = 0i64;
    let mut l266: i64 = 0i64;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i64 = 0i64;
    let mut l278: i64 = 0i64;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l4 = 1116692i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l8, 16u32, l7)?;
    l3 = l8;
    l9 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l12, l11) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
            l13 = s_i32_0;
            'blk_3: {
                l14 = l13;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l14, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l15 = l3;
                        l16 = l13;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, l16, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l3, host)?;
                                l18 = s_i64_0;
                                l19 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l18, l19, host)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                l17 = s_i32_0;
                                l20 = l17;
                                l21 = l3;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l20, l21, host)?;
                                l22 = l17;
                                l23 = l13;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l22, l23, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l17, host)?;
                                l3 = s_i32_0;
                            } else {
                            }
                        }
                        l24 = l13;
                        l25 = 1116647i64;
                        l26 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l27 = s_i32_0;
                        ops::i64_store(vm, 0, l27, 0u32, l25)?;
                        ops::i64_store(vm, 0, l27, 8u32, l26)?;
                        l28 = l27;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, l28, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                l29 = l13;
                                l30 = 1116648i64;
                                l31 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l32 = s_i32_0;
                                ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                l33 = l32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l29, l33, host)?;
                            }
                        }
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l34 = l3;
                                l35 = 1116647i64;
                                l36 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l37 = s_i32_0;
                                ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                l38 = l37;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l34, l38, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l3, host)?;
                                        l40 = s_i64_0;
                                        l41 = 1i64;
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l40, l41, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                        l39 = s_i32_0;
                                        l42 = l39;
                                        l43 = l3;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l42, l43, host)?;
                                        l44 = l39;
                                        l45 = 1116647i64;
                                        l46 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l47 = s_i32_0;
                                        ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                        ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                        l48 = l47;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l44, l48, host)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l39, host)?;
                                        l3 = s_i32_0;
                                    } else {
                                    }
                                }
                                l49 = l3;
                                l50 = 1116648i64;
                                l51 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l52 = s_i32_0;
                                ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                l53 = l52;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l53, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                'blk_9: {
                                    if s_i32_0 != 0 {
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l3, host)?;
                                        l55 = s_i64_0;
                                        l56 = 1i64;
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l55, l56, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                        l54 = s_i32_0;
                                        l57 = l54;
                                        l58 = l3;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l57, l58, host)?;
                                        l59 = l54;
                                        l60 = 1116648i64;
                                        l61 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l62 = s_i32_0;
                                        ops::i64_store(vm, 0, l62, 0u32, l60)?;
                                        ops::i64_store(vm, 0, l62, 8u32, l61)?;
                                        l63 = l62;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l59, l63, host)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l54, host)?;
                                        l3 = s_i32_0;
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1, host)?;
    l65 = s_i64_0;
    l66 = 512i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l65, l66, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
    l64 = s_i32_0;
    l67 = l64;
    l68 = 1114671i64;
    l69 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    l71 = l70;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l67, l71, host)?;
    l72 = l64;
    l73 = 1114387i64;
    l74 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l75 = s_i32_0;
    ops::i64_store(vm, 0, l75, 0u32, l73)?;
    ops::i64_store(vm, 0, l75, 8u32, l74)?;
    l76 = l75;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l72, l76, host)?;
    l77 = l64;
    l78 = 1114387i64;
    l79 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    l81 = l80;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l77, l81, host)?;
    l82 = 1114723i64;
    l83 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l84 = s_i32_0;
    ops::i64_store(vm, 0, l84, 0u32, l82)?;
    ops::i64_store(vm, 0, l84, 8u32, l83)?;
    l85 = l84;
    l86 = 1114683i64;
    l87 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l88 = s_i32_0;
    ops::i64_store(vm, 0, l88, 0u32, l86)?;
    ops::i64_store(vm, 0, l88, 8u32, l87)?;
    l89 = l88;
    l90 = 1114726i64;
    l91 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i64_store(vm, 0, l92, 0u32, l90)?;
    ops::i64_store(vm, 0, l92, 8u32, l91)?;
    l93 = l92;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
    ops::i32_store(vm, 0, l94, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l94, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l94, 16u32, l85)?;
    ops::i32_store(vm, 0, l94, 20u32, l89)?;
    ops::i32_store(vm, 0, l94, 24u32, l93)?;
    l95 = l94;
    l96 = l3;
    s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
    l97 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
    l98 = s_i32_0;
    l99 = 0i32;
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l99, l98) != 0 {
                break 'blk_10;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l97, ops::i32_mul(l99, 4i32)), 0u32)?;
            l100 = s_i32_0;
            'blk_12: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l102 = s_i32_0;
                ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                l101 = l102;
                l103 = l95;
                s_i32_0 = ops::i32_load(vm, 0, l103, 0u32)?;
                l104 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                l105 = s_i32_0;
                l106 = 0i32;
                'blk_13: {
                    'blk_14: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l106, l105) != 0 {
                            break 'blk_13;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l104, ops::i32_mul(l106, 4i32)), 0u32)?;
                        l107 = s_i32_0;
                        'blk_15: {
                            l108 = l2;
                            l109 = l100;
                            l110 = l107;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l108, l109, l110, host)?;
                            l111 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l111, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l112 = l2;
                                    l113 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l111, 12u32)?;
                                    l114 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i32_store(vm, 0, l115, 0u32, l112)?;
                                    ops::i32_store8(vm, 0, l115, 4u32, l113)?;
                                    ops::i32_store(vm, 0, l115, 8u32, l114)?;
                                    l116 = l115;
                                    return Ok(l116);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l111, 8u32)?;
                            l117 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
                            l118 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
                            l119 = s_i32_0;
                            l120 = 0i32;
                            'blk_17: {
                                'blk_18: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l120, l119) != 0 {
                                        break 'blk_17;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l118, ops::i32_mul(l120, 4i32)), 0u32)?;
                                    l121 = s_i32_0;
                                    'blk_19: {
                                        s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                                        l122 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l122, host)?;
                                        l123 = s_i32_0;
                                        l124 = l123;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l124, host)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                        'blk_20: {
                                            if s_i32_0 != 0 {
                                                break 'blk_19;
                                            } else {
                                            }
                                        }
                                        l125 = l2;
                                        l126 = 1i32;
                                        l127 = 1114758i64;
                                        l128 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l129 = s_i32_0;
                                        ops::i64_store(vm, 0, l129, 0u32, l127)?;
                                        ops::i64_store(vm, 0, l129, 8u32, l128)?;
                                        l130 = l129;
                                        l131 = 1i32;
                                        s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                                        l132 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l132, host)?;
                                        l133 = s_i32_0;
                                        l134 = 0i32;
                                        l135 = 1114112i64;
                                        l136 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l137 = s_i32_0;
                                        ops::i64_store(vm, 0, l137, 0u32, l135)?;
                                        ops::i64_store(vm, 0, l137, 8u32, l136)?;
                                        l138 = l137;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l125, l126, l130, l131, l133, l134, l138, host)?;
                                        l139 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l139, 0u32)?;
                                        l2 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l139, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                        'blk_21: {
                                            if s_i32_0 != 0 {
                                                l140 = l2;
                                                l141 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l139, 12u32)?;
                                                l142 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                l143 = s_i32_0;
                                                ops::i32_store(vm, 0, l143, 0u32, l140)?;
                                                ops::i32_store8(vm, 0, l143, 4u32, l141)?;
                                                ops::i32_store(vm, 0, l143, 8u32, l142)?;
                                                l144 = l143;
                                                return Ok(l144);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l139, 8u32)?;
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
                                        l145 = s_i64_0;
                                        l146 = 0i64;
                                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l145, l146, host)?;
                                        'blk_22: {
                                            if s_i32_0 != 0 {
                                                break 'blk_19;
                                            } else {
                                            }
                                        }
                                        l147 = l2;
                                        l148 = l123;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l147, l148, host)?;
                                        l149 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l149, 0u32)?;
                                        l2 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l149, 4u32)?;
                                        l150 = s_i32_0;
                                        l151 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l150, l151, host)?;
                                        'blk_23: {
                                            if s_i32_0 != 0 {
                                                l152 = l2;
                                                l153 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l149, 8u32)?;
                                                l154 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                l155 = s_i32_0;
                                                ops::i32_store(vm, 0, l155, 0u32, l152)?;
                                                ops::i32_store8(vm, 0, l155, 4u32, l153)?;
                                                ops::i32_store(vm, 0, l155, 8u32, l154)?;
                                                l156 = l155;
                                                return Ok(l156);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l149, 4u32)?;
                                        l157 = s_i32_0;
                                        l158 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l157, l158, host)?;
                                        'blk_24: {
                                            if s_i32_0 != 0 {
                                                break 'blk_19;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l149, 8u32)?;
                                        l159 = s_i32_0;
                                        l160 = l159;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l160, host)?;
                                        'blk_25: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                l161 = l159;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l161, host)?;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                        'blk_26: {
                                            if s_i32_0 != 0 {
                                                break 'blk_19;
                                            } else {
                                            }
                                        }
                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l159, host)?;
                                        l163 = s_i64_0;
                                        l164 = 2i64;
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l163, l164, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                        l162 = s_i32_0;
                                        l165 = l159;
                                        l166 = 0i64;
                                        l167 = 1114112i64;
                                        l168 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l169 = s_i32_0;
                                        ops::i64_store(vm, 0, l169, 0u32, l167)?;
                                        ops::i64_store(vm, 0, l169, 8u32, l168)?;
                                        l170 = l169;
                                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l165, l166, l170, host)?;
                                        l171 = s_i32_0;
                                        l172 = 1116039i64;
                                        l173 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l174 = s_i32_0;
                                        ops::i64_store(vm, 0, l174, 0u32, l172)?;
                                        ops::i64_store(vm, 0, l174, 8u32, l173)?;
                                        l175 = l174;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l171, l175, host)?;
                                        'blk_27: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l176 = l162;
                                                l177 = 1116039i64;
                                                l178 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l179 = s_i32_0;
                                                ops::i64_store(vm, 0, l179, 0u32, l177)?;
                                                ops::i64_store(vm, 0, l179, 8u32, l178)?;
                                                vm.deduct_1(host)?;
                                                l180 = l179;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l176, l180, host)?;
                                                l181 = l162;
                                                l182 = l159;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l181, l182, host)?;
                                                l183 = l162;
                                                l184 = 1116040i64;
                                                l185 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l186 = s_i32_0;
                                                ops::i64_store(vm, 0, l186, 0u32, l184)?;
                                                ops::i64_store(vm, 0, l186, 8u32, l185)?;
                                                l187 = l186;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l183, l187, host)?;
                                            } else {
                                                l188 = l162;
                                                l189 = l159;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l188, l189, host)?;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l162, host)?;
                                        l190 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l139, 8u32)?;
                                        l191 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l191, 0u32)?;
                                        vm.deduct_1(host)?;
                                        l192 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l191, 4u32)?;
                                        l193 = s_i32_0;
                                        l194 = 0i32;
                                        'blk_28: {
                                            'blk_29: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l194, l193) != 0 {
                                                    break 'blk_28;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l192, ops::i32_mul(l194, 4i32)), 0u32)?;
                                                l195 = s_i32_0;
                                                'blk_30: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l195, 12u32)?;
                                                    l196 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l196, host)?;
                                                    l197 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l199 = s_i32_0;
                                                    ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                                                    ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                                                    l198 = l199;
                                                    l200 = l197;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l200, host)?;
                                                    'blk_31: {
                                                        if s_i32_0 != 0 {
                                                            l201 = l2;
                                                            l202 = l197;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l201, l202, host)?;
                                                            l203 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l203, 0u32)?;
                                                            l2 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l203, 4u32)?;
                                                            l204 = s_i32_0;
                                                            l205 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l204, l205, host)?;
                                                            'blk_32: {
                                                                if s_i32_0 != 0 {
                                                                    l206 = l2;
                                                                    l207 = 0i32;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
                                                                    l208 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                                    l209 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l209, 0u32, l206)?;
                                                                    ops::i32_store8(vm, 0, l209, 4u32, l207)?;
                                                                    ops::i32_store(vm, 0, l209, 8u32, l208)?;
                                                                    l210 = l209;
                                                                    return Ok(l210);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l203, 4u32)?;
                                                            l211 = s_i32_0;
                                                            l212 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l211, l212, host)?;
                                                            'blk_33: {
                                                                if s_i32_0 != 0 {
                                                                    break 'blk_30;
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l203, 8u32)?;
                                                            l198 = s_i32_0;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l195, 12u32)?;
                                                            l213 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                            l214 = s_i32_0;
                                                            ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
                                                            ops::i32_store(vm, 0, l214, 4u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l214, 8u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l214, 16u32, l213)?;
                                                            l198 = l214;
                                                        }
                                                    }
                                                    l215 = 0i32;
                                                    l216 = l101;
                                                    s_i32_0 = ops::i32_load(vm, 0, l216, 0u32)?;
                                                    l217 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l216, 4u32)?;
                                                    l218 = s_i32_0;
                                                    l219 = 0i32;
                                                    'blk_34: {
                                                        'blk_35: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l219, l218) != 0 {
                                                                break 'blk_34;
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l217, ops::i32_mul(l219, 4i32)), 0u32)?;
                                                            l220 = s_i32_0;
                                                            'blk_36: {
                                                                l221 = l220;
                                                                l222 = l198;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l221, l222, host)?;
                                                                'blk_37: {
                                                                    if s_i32_0 != 0 {
                                                                        l215 = 1i32;
                                                                        break 'blk_34;
                                                                    } else {
                                                                    }
                                                                }
                                                            }
                                                            l219 = ops::i32_add(l219, 1i32);
                                                            continue 'blk_35;
                                                            break 'blk_35;
                                                        }
                                                    }
                                                    'blk_38: {
                                                        if l215 != 0 {
                                                            break 'blk_30;
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l101, host)?;
                                                    l224 = s_i64_0;
                                                    l225 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l224, l225, host)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                                    l223 = s_i32_0;
                                                    l226 = l223;
                                                    l227 = l101;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l226, l227, host)?;
                                                    l228 = l223;
                                                    l229 = l198;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l228, l229, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l223, host)?;
                                                    l101 = s_i32_0;
                                                    l230 = l64;
                                                    l231 = 1114626i64;
                                                    l232 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l233 = s_i32_0;
                                                    ops::i64_store(vm, 0, l233, 0u32, l231)?;
                                                    ops::i64_store(vm, 0, l233, 8u32, l232)?;
                                                    l234 = l233;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l230, l234, host)?;
                                                    l235 = l64;
                                                    l236 = 1114422i64;
                                                    l237 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l238 = s_i32_0;
                                                    ops::i64_store(vm, 0, l238, 0u32, l236)?;
                                                    ops::i64_store(vm, 0, l238, 8u32, l237)?;
                                                    l239 = l238;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l235, l239, host)?;
                                                    l240 = l64;
                                                    l241 = 1114387i64;
                                                    l242 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l243 = s_i32_0;
                                                    ops::i64_store(vm, 0, l243, 0u32, l241)?;
                                                    ops::i64_store(vm, 0, l243, 8u32, l242)?;
                                                    l244 = l243;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l240, l244, host)?;
                                                    l245 = l64;
                                                    l246 = l100;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l245, l246, host)?;
                                                    l247 = l198;
                                                    s_i32_0 = ops::i32_load(vm, 0, l247, 0u32)?;
                                                    l248 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l247, 4u32)?;
                                                    l249 = s_i32_0;
                                                    l250 = 0i32;
                                                    'blk_39: {
                                                        'blk_40: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l250, l249) != 0 {
                                                                break 'blk_39;
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l248, ops::i32_mul(l250, 4i32)), 0u32)?;
                                                            l251 = s_i32_0;
                                                            'blk_41: {
                                                                l252 = l64;
                                                                l253 = 1114424i64;
                                                                l254 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                l255 = s_i32_0;
                                                                ops::i64_store(vm, 0, l255, 0u32, l253)?;
                                                                ops::i64_store(vm, 0, l255, 8u32, l254)?;
                                                                l256 = l255;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l252, l256, host)?;
                                                                l257 = l64;
                                                                l258 = l251;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l257, l258, host)?;
                                                            }
                                                            l250 = ops::i32_add(l250, 1i32);
                                                            continue 'blk_40;
                                                            break 'blk_40;
                                                        }
                                                    }
                                                    l259 = l64;
                                                    l260 = 1114423i64;
                                                    l261 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l262 = s_i32_0;
                                                    ops::i64_store(vm, 0, l262, 0u32, l260)?;
                                                    ops::i64_store(vm, 0, l262, 8u32, l261)?;
                                                    l263 = l262;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l259, l263, host)?;
                                                    l264 = l64;
                                                    l265 = 1114424i64;
                                                    l266 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l267 = s_i32_0;
                                                    ops::i64_store(vm, 0, l267, 0u32, l265)?;
                                                    ops::i64_store(vm, 0, l267, 8u32, l266)?;
                                                    l268 = l267;
                                                    vm.deduct_1(host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l264, l268, host)?;
                                                    l269 = l64;
                                                    l270 = l190;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l269, l270, host)?;
                                                    l271 = l64;
                                                    l272 = 1114627i64;
                                                    l273 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l274 = s_i32_0;
                                                    ops::i64_store(vm, 0, l274, 0u32, l272)?;
                                                    ops::i64_store(vm, 0, l274, 8u32, l273)?;
                                                    l275 = l274;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l271, l275, host)?;
                                                }
                                                l194 = ops::i32_add(l194, 1i32);
                                                continue 'blk_29;
                                                break 'blk_29;
                                            }
                                        }
                                    }
                                    l120 = ops::i32_add(l120, 1i32);
                                    continue 'blk_18;
                                    break 'blk_18;
                                }
                            }
                        }
                        l106 = ops::i32_add(l106, 1i32);
                        continue 'blk_14;
                        break 'blk_14;
                    }
                }
            }
            l99 = ops::i32_add(l99, 1i32);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    l276 = l64;
    l277 = 1114672i64;
    l278 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l279 = s_i32_0;
    ops::i64_store(vm, 0, l279, 0u32, l277)?;
    ops::i64_store(vm, 0, l279, 8u32, l278)?;
    l280 = l279;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l276, l280, host)?;
    l281 = l64;
    l282 = l1;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l281, l282, host)?;
    l283 = l2;
    l284 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l64, host)?;
    l285 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l286 = s_i32_0;
    ops::i32_store(vm, 0, l286, 0u32, l283)?;
    ops::i32_store8(vm, 0, l286, 4u32, l284)?;
    ops::i32_store(vm, 0, l286, 8u32, l285)?;
    l287 = l286;
    return Ok(l287);
    }

    #[inline(never)]
    pub fn f_0facd4e309da(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l1 = s_i32_0;
    l2 = l1;
    l3 = 1116304i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l6, host)?;
    l7 = l1;
    l8 = 1114428i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, l11, host)?;
    l12 = l1;
    l13 = 1116315i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l12, l16, host)?;
    l17 = l1;
    l18 = 1114630i64;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l17, l21, host)?;
    l22 = l1;
    l23 = 1114428i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l22, l26, host)?;
    l27 = l1;
    l28 = 1116688i64;
    l29 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i64_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l27, l31, host)?;
    l32 = l1;
    l33 = 2228427i64;
    l34 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    l36 = l35;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l32, l36, host)?;
    l37 = l1;
    l38 = 1114382i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l37, l41, host)?;
    l42 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l43 = s_i32_0;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 112i32)?;
    l44 = l43;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l44, host)?;
    l45 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l42, l45, host)?;
    l46 = l1;
    l47 = 1114383i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    l50 = l49;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l46, l50, host)?;
    l51 = l1;
    l52 = 1116317i64;
    l53 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l54 = s_i32_0;
    ops::i64_store(vm, 0, l54, 0u32, l52)?;
    ops::i64_store(vm, 0, l54, 8u32, l53)?;
    l55 = l54;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l51, l55, host)?;
    l56 = l1;
    l57 = 1116688i64;
    l58 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    l60 = l59;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l56, l60, host)?;
    l61 = l1;
    l62 = 2228427i64;
    l63 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    l65 = l64;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l61, l65, host)?;
    l66 = l1;
    l67 = 1114382i64;
    l68 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l69 = s_i32_0;
    ops::i64_store(vm, 0, l69, 0u32, l67)?;
    ops::i64_store(vm, 0, l69, 8u32, l68)?;
    l70 = l69;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l66, l70, host)?;
    l71 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
    ops::i32_store(vm, 0, l72, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l72, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l72, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l72, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l72, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l72, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l72, 20u32, 116i32)?;
    l73 = l72;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l73, host)?;
    l74 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l71, l74, host)?;
    l75 = l1;
    l76 = 1114383i64;
    l77 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i64_store(vm, 0, l78, 0u32, l76)?;
    ops::i64_store(vm, 0, l78, 8u32, l77)?;
    l79 = l78;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l75, l79, host)?;
    l80 = l1;
    l81 = 1116323i64;
    l82 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l83 = s_i32_0;
    ops::i64_store(vm, 0, l83, 0u32, l81)?;
    ops::i64_store(vm, 0, l83, 8u32, l82)?;
    l84 = l83;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l80, l84, host)?;
    l85 = l0;
    l86 = 1114367i64;
    l87 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l88 = s_i32_0;
    ops::i64_store(vm, 0, l88, 0u32, l86)?;
    ops::i64_store(vm, 0, l88, 8u32, l87)?;
    l89 = l88;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l85, l89, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l90 = l0;
            l91 = 1114382i64;
            l92 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l93 = s_i32_0;
            ops::i64_store(vm, 0, l93, 0u32, l91)?;
            ops::i64_store(vm, 0, l93, 8u32, l92)?;
            l94 = l93;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l90, l94, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l95 = l1;
            l96 = 1114367i64;
            l97 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i64_store(vm, 0, l98, 0u32, l96)?;
            ops::i64_store(vm, 0, l98, 8u32, l97)?;
            l99 = l98;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l95, l99, host)?;
        } else {
        }
    }
    l100 = l1;
    l101 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l100, l101, host)?;
    l102 = l1;
    l103 = 1116314i64;
    l104 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l105 = s_i32_0;
    ops::i64_store(vm, 0, l105, 0u32, l103)?;
    ops::i64_store(vm, 0, l105, 8u32, l104)?;
    l106 = l105;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l102, l106, host)?;
    l107 = l1;
    l108 = 1114428i64;
    l109 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i64_store(vm, 0, l110, 0u32, l108)?;
    ops::i64_store(vm, 0, l110, 8u32, l109)?;
    l111 = l110;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l107, l111, host)?;
    l112 = l1;
    l113 = 1114382i64;
    l114 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i64_store(vm, 0, l115, 0u32, l113)?;
    ops::i64_store(vm, 0, l115, 8u32, l114)?;
    l116 = l115;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l112, l116, host)?;
    l117 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l118, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l118, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l118, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l118, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l118, 20u32, 116i32)?;
    l119 = l118;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l119, host)?;
    l120 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l117, l120, host)?;
    l121 = l1;
    l122 = 1114383i64;
    l123 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l124 = s_i32_0;
    ops::i64_store(vm, 0, l124, 0u32, l122)?;
    ops::i64_store(vm, 0, l124, 8u32, l123)?;
    l125 = l124;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l121, l125, host)?;
    l126 = l1;
    l127 = 1116324i64;
    l128 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l129 = s_i32_0;
    ops::i64_store(vm, 0, l129, 0u32, l127)?;
    ops::i64_store(vm, 0, l129, 8u32, l128)?;
    l130 = l129;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l126, l130, host)?;
    l131 = l1;
    l132 = 1116316i64;
    l133 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l134 = s_i32_0;
    ops::i64_store(vm, 0, l134, 0u32, l132)?;
    ops::i64_store(vm, 0, l134, 8u32, l133)?;
    l135 = l134;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l131, l135, host)?;
    l136 = l1;
    l137 = 1116305i64;
    l138 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l139 = s_i32_0;
    ops::i64_store(vm, 0, l139, 0u32, l137)?;
    ops::i64_store(vm, 0, l139, 8u32, l138)?;
    l140 = l139;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l136, l140, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l141 = s_i32_0;
    return Ok(l141);
    }

    #[inline(never)]
    pub fn f_804216f88dd8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l7 = s_i32_0;
    l8 = 1114376i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
    l13 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l7, host)?;
    l15 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l13, host)?;
    l16 = s_i64_0;
    l17 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l16, l17, host)?;
    l18 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l15, l18, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
    l14 = s_i32_0;
    l19 = l14;
    l20 = 1116052i64;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, l23, host)?;
    l24 = l14;
    l25 = l7;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l24, l25, host)?;
    l26 = l14;
    l27 = l13;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, l27, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l14, host)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l28, l29, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
    l32 = s_i32_0;
    l33 = l32;
    l34 = 0i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l33, l34, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            l36 = s_i32_0;
            l37 = 1114376i64;
            l38 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l36, l40, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l35, 16u32)?;
                    l41 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l32, host)?;
                    l42 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l41, l42, host)?;
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l43 = s_i32_0;
            l44 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 49i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l45, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l45, 24u32, 3763092978818883684i64)?;
            ops::i64_store(vm, 0, l45, 32u32, 8391737126163521584i64)?;
            ops::i64_store(vm, 0, l45, 40u32, 8317708090562933280i64)?;
            ops::i32_store8(vm, 0, l45, 48u32, 101i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l46, host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l43)?;
            ops::i32_store8(vm, 0, l48, 4u32, l44)?;
            ops::i32_store(vm, 0, l48, 8u32, l47)?;
            l49 = l48;
            return Ok(l49);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l50 = s_i32_0;
    l51 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, l50)?;
    ops::i32_store8(vm, 0, l53, 4u32, l51)?;
    ops::i32_store(vm, 0, l53, 8u32, l52)?;
    l54 = l53;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_d00db0a278bc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i64 = 0i64;
    let mut l235: i64 = 0i64;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i64 = 0i64;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i64 = 0i64;
    let mut l294: i64 = 0i64;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i64 = 0i64;
    let mut l332: i64 = 0i64;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i64 = 0i64;
    let mut l347: i64 = 0i64;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i64 = 0i64;
    let mut l358: i64 = 0i64;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i64 = 0i64;
    let mut l372: i64 = 0i64;
    let mut l373: i64 = 0i64;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i64 = 0i64;
    let mut l379: i64 = 0i64;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i32 = 0i32;
    let mut l384: i64 = 0i64;
    let mut l385: i64 = 0i64;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i64 = 0i64;
    let mut l391: i64 = 0i64;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i32 = 0i32;
    let mut l395: i32 = 0i32;
    let mut l396: i64 = 0i64;
    let mut l397: i64 = 0i64;
    let mut l398: i32 = 0i32;
    let mut l399: i32 = 0i32;
    let mut l400: i32 = 0i32;
    let mut l401: i64 = 0i64;
    let mut l402: i64 = 0i64;
    let mut l403: i32 = 0i32;
    let mut l404: i32 = 0i32;
    let mut l405: i32 = 0i32;
    let mut l406: i32 = 0i32;
    let mut l407: i32 = 0i32;
    let mut l408: i32 = 0i32;
    let mut l409: i32 = 0i32;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i32 = 0i32;
    let mut l429: i32 = 0i32;
    let mut l430: i32 = 0i32;
    let mut l431: i32 = 0i32;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i32 = 0i32;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i32 = 0i32;
    let mut l438: i32 = 0i32;
    let mut l439: i32 = 0i32;
    let mut l440: i32 = 0i32;
    let mut l441: i32 = 0i32;
    let mut l442: i32 = 0i32;
    let mut l443: i32 = 0i32;
    let mut l444: i32 = 0i32;
    let mut l445: i32 = 0i32;
    let mut l446: i32 = 0i32;
    let mut l447: i32 = 0i32;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i32 = 0i32;
    let mut l451: i32 = 0i32;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i32 = 0i32;
    let mut l457: i32 = 0i32;
    let mut l458: i32 = 0i32;
    let mut l459: i32 = 0i32;
    let mut l460: i32 = 0i32;
    let mut l461: i32 = 0i32;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i64 = 0i64;
    let mut l466: i64 = 0i64;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i64 = 0i64;
    let mut l471: i64 = 0i64;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i32 = 0i32;
    let mut l477: i32 = 0i32;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i32 = 0i32;
    let mut l481: i32 = 0i32;
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i32 = 0i32;
    let mut l494: i32 = 0i32;
    let mut l495: i32 = 0i32;
    let mut l496: i32 = 0i32;
    let mut l497: i32 = 0i32;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i32 = 0i32;
    let mut l501: i32 = 0i32;
    let mut l502: i32 = 0i32;
    let mut l503: i32 = 0i32;
    let mut l504: i32 = 0i32;
    let mut l505: i32 = 0i32;
    let mut l506: i32 = 0i32;
    let mut l507: i32 = 0i32;
    let mut l508: i32 = 0i32;
    let mut l509: i32 = 0i32;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i32 = 0i32;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
    let mut l521: i32 = 0i32;
    let mut l522: i32 = 0i32;
    let mut l523: i64 = 0i64;
    let mut l524: i64 = 0i64;
    let mut l525: i64 = 0i64;
    let mut l526: i32 = 0i32;
    let mut l527: i64 = 0i64;
    let mut l528: i64 = 0i64;
    let mut l529: i64 = 0i64;
    let mut l530: i32 = 0i32;
    let mut l531: i32 = 0i32;
    let mut l532: i32 = 0i32;
    let mut l533: i64 = 0i64;
    let mut l534: i64 = 0i64;
    let mut l535: i32 = 0i32;
    let mut l536: i32 = 0i32;
    let mut l537: i32 = 0i32;
    let mut l538: i64 = 0i64;
    let mut l539: i64 = 0i64;
    let mut l540: i64 = 0i64;
    let mut l541: i64 = 0i64;
    let mut l542: i64 = 0i64;
    let mut l543: i32 = 0i32;
    let mut l544: i32 = 0i32;
    let mut l545: i32 = 0i32;
    let mut l546: i64 = 0i64;
    let mut l547: i64 = 0i64;
    let mut l548: i32 = 0i32;
    let mut l549: i32 = 0i32;
    let mut l550: i32 = 0i32;
    let mut l551: i32 = 0i32;
    let mut l552: i32 = 0i32;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
    let mut l555: i32 = 0i32;
    let mut l556: i32 = 0i32;
    let mut l557: i32 = 0i32;
    let mut l558: i32 = 0i32;
    let mut l559: i32 = 0i32;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i32 = 0i32;
    let mut l564: i32 = 0i32;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    l3 = l0;
    l4 = 0i64;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l3, l4, host)?;
    l2 = s_i64_0;
    l5 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 54i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l7, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l7, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l7, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l7, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l7, 53u32, 110i32)?;
            l8 = l7;
            let __t0 = l8;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
        } else {
        }
    }
    l9 = l0;
    l10 = l2;
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l9, l10, l14, host)?;
    l15 = s_i32_0;
    l16 = l1;
    l17 = l15;
    l18 = 1116720i64;
    l19 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l16, l17, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l23 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l23)?;
            ops::i32_store(vm, 0, l27, 4u32, l25)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l28));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 5u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 66i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l29, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l29, 40u32, 2338621054691339372i64)?;
            ops::i64_store(vm, 0, l29, 48u32, 7599578554797876578i64)?;
            ops::i64_store(vm, 0, l29, 56u32, 3905219437600467060i64)?;
            ops::i32_store8(vm, 0, l29, 64u32, 48i32)?;
            ops::i32_store8(vm, 0, l29, 65u32, 56i32)?;
            l30 = l29;
            let __t1 = l30;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t1);
        } else {
        }
    }
    l31 = l0;
    l32 = l2;
    l33 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l32, l33, host)?;
    l34 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l31, l34, host)?;
    l2 = s_i64_0;
    l35 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
    l36 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l35, l36, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 66i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l37, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l37, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l37, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l37, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l37, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l37, 56u32, 7308626857453232221i64)?;
            ops::i32_store8(vm, 0, l37, 64u32, 110i32)?;
            ops::i32_store8(vm, 0, l37, 65u32, 116i32)?;
            l38 = l37;
            let __t2 = l38;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t2);
        } else {
        }
    }
    l39 = 0i32;
    l40 = l0;
    l41 = l2;
    l42 = 1114112i64;
    l43 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i64_store(vm, 0, l44, 0u32, l42)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    l45 = l44;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l40, l41, l45, host)?;
    l46 = s_i32_0;
    l47 = 1114370i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    l50 = l49;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l46, l50, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l39 = 1i32;
            l51 = l0;
            l52 = l2;
            l53 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l52, l53, host)?;
            l54 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l51, l54, host)?;
            l2 = s_i64_0;
        } else {
        }
    }
    l55 = l0;
    l56 = l2;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l55, l56, host)?;
    l57 = s_i32_0;
    l58 = l57;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    l59 = s_i32_0;
    l60 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l59, l60, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
            l61 = s_i32_0;
            l62 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l61, 8u32)?;
            l63 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l62, l63, host)?;
            l2 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
            l64 = s_i32_0;
            l65 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            l68 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l65)?;
            ops::i32_store(vm, 0, l69, 4u32, l67)?;
            ops::i32_store(vm, 0, l69, 8u32, l68)?;
            l70 = l69;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l70));
        }
    }
    l71 = s_i32_0;
    'blk_7: {
        if l39 != 0 {
            l72 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
            l73 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l72, l73, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l74 = l0;
                    l75 = l2;
                    l76 = 1114112i64;
                    l77 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                    l79 = l78;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l74, l75, l79, host)?;
                    l80 = s_i32_0;
                    l81 = 1114371i64;
                    l82 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l80, l84, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 84i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 68i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 68i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l85, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l85, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l85, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l85, 40u32, 7310579615589884272i64)?;
                    ops::i64_store(vm, 0, l85, 48u32, 7593478464387358834i64)?;
                    ops::i64_store(vm, 0, l85, 56u32, 4836987397590902126i64)?;
                    ops::i64_store(vm, 0, l85, 64u32, 7152970142848544367i64)?;
                    ops::i64_store(vm, 0, l85, 72u32, 8022150560166868051i64)?;
                    ops::i32_store8(vm, 0, l85, 80u32, 87i32)?;
                    ops::i32_store8(vm, 0, l85, 81u32, 97i32)?;
                    ops::i32_store8(vm, 0, l85, 82u32, 115i32)?;
                    ops::i32_store8(vm, 0, l85, 83u32, 109i32)?;
                    l86 = l85;
                    let __t3 = l86;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t3);
                } else {
                }
            }
            l87 = l0;
            l88 = l2;
            l89 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l88, l89, host)?;
            l90 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l87, l90, host)?;
            l2 = s_i64_0;
        } else {
        }
    }
    l91 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
    l92 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l91, l92, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 88i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 72i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 72i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l93, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l93, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l93, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l93, 40u32, 8243122676036563822i64)?;
            ops::i64_store(vm, 0, l93, 48u32, 8390880615077987104i64)?;
            ops::i64_store(vm, 0, l93, 56u32, 7453010373643559748i64)?;
            ops::i64_store(vm, 0, l93, 64u32, 6566368599027969876i64)?;
            ops::i64_store(vm, 0, l93, 72u32, 2332133905960957043i64)?;
            ops::i64_store(vm, 0, l93, 80u32, 8389754676633367137i64)?;
            l94 = l93;
            let __t4 = l94;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t4);
        } else {
        }
    }
    l96 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l96, host)?;
    l95 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
    l97 = s_i64_0;
    l98 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l97, l98, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 83i32, host)?;
            vm.deduct_1(host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l99, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l99, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l99, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l99, 40u32, 7165055622724282226i64)?;
            ops::i64_store(vm, 0, l99, 48u32, 8026294645344791925i64)?;
            ops::i64_store(vm, 0, l99, 56u32, 7935469461478405230i64)?;
            ops::i64_store(vm, 0, l99, 64u32, 8391722768137527407i64)?;
            ops::i64_store(vm, 0, l99, 72u32, 7741533966962549345i64)?;
            ops::i32_store8(vm, 0, l99, 80u32, 101i32)?;
            ops::i32_store8(vm, 0, l99, 81u32, 110i32)?;
            ops::i32_store8(vm, 0, l99, 82u32, 115i32)?;
            l100 = l99;
            let __t5 = l100;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t5);
        } else {
        }
    }
    l101 = l95;
    vm.deduct_1(host)?;
    l102 = 0i64;
    l103 = 1114112i64;
    l104 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l105 = s_i32_0;
    ops::i64_store(vm, 0, l105, 0u32, l103)?;
    ops::i64_store(vm, 0, l105, 8u32, l104)?;
    l106 = l105;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l101, l102, l106, host)?;
    l107 = s_i32_0;
    l109 = l107;
    l110 = 1114753i64;
    l111 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i64_store(vm, 0, l112, 0u32, l110)?;
    ops::i64_store(vm, 0, l112, 8u32, l111)?;
    l113 = l112;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l109, l113, host)?;
    l108 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l108, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l114 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l114, host)?;
            l115 = s_i32_0;
            l116 = 8589934592i64;
            l117 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l118 = s_i32_0;
            ops::i64_store(vm, 0, l118, 0u32, l116)?;
            ops::i64_store(vm, 0, l118, 8u32, l117)?;
            l119 = l118;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l115, l119, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l120 = l1;
            l121 = l107;
            l122 = 1114753i64;
            l123 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i64_store(vm, 0, l124, 0u32, l122)?;
            ops::i64_store(vm, 0, l124, 8u32, l123)?;
            l125 = l124;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l120, l121, l125, host)?;
            l126 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l127 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                    ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                    l129 = l128;
                    s_i32_0 = ops::i32_load(vm, 0, l126, 8u32)?;
                    l130 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store(vm, 0, l131, 0u32, l127)?;
                    ops::i32_store(vm, 0, l131, 4u32, l129)?;
                    ops::i32_store(vm, 0, l131, 8u32, l130)?;
                    l132 = l131;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l132));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 5u32)?;
            l108 = s_i32_0;
        } else {
        }
    }
    'blk_15: {
        if l108 != 0 {
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, s_i64_0, host)?;
            l133 = s_i32_0;
            l134 = l133;
            l135 = 1114753i64;
            l136 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l137 = s_i32_0;
            ops::i64_store(vm, 0, l137, 0u32, l135)?;
            ops::i64_store(vm, 0, l137, 8u32, l136)?;
            l138 = l137;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l134, l138, host)?;
            l139 = l95;
            l140 = 1i64;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
            l141 = s_i64_0;
            l142 = l140;
            l143 = l141;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l142, l143, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l144 = l141;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l139, host)?;
                    l145 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l144, l145, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    l146 = 1i32;
                    l147 = l139;
                    l148 = l140;
                    l149 = l141;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 22usize, l147, l148, l149, host)?;
                    l150 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store8(vm, 0, l151, 0u32, l146)?;
                    ops::i32_store(vm, 0, l151, 4u32, l150)?;
                    s_i32_0 = l151;
                } else {
                    l152 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l153 = s_i32_0;
                    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                    ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                    l154 = l153;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l155 = s_i32_0;
                    ops::i32_store8(vm, 0, l155, 0u32, l152)?;
                    ops::i32_store(vm, 0, l155, 4u32, l154)?;
                    s_i32_0 = l155;
                }
            }
            l156 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l156, 0u32)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l156, 4u32)?;
                    l157 = s_i32_0;
                    l158 = l133;
                    l159 = l157;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l158, l159, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l133, host)?;
            l160 = s_i32_0;
            l161 = l160;
            l162 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, l161, l162, host)?;
            l163 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
            l164 = s_i32_0;
            l165 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l164, l165, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 4u32)?;
                    l166 = s_i32_0;
                    l167 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l167, host)?;
                    l168 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l168, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l168, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l169 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l170 = s_i32_0;
                            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                            ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                            l171 = l170;
                            s_i32_0 = ops::i32_load(vm, 0, l168, 12u32)?;
                            l172 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l173 = s_i32_0;
                            ops::i32_store(vm, 0, l173, 0u32, l169)?;
                            ops::i32_store(vm, 0, l173, 4u32, l171)?;
                            ops::i32_store(vm, 0, l173, 8u32, l172)?;
                            l174 = l173;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l174));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l168, 8u32)?;
                    l175 = s_i32_0;
                    l176 = 0i64;
                    l177 = l176;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l175, host)?;
                    l178 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l177, l178, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            l179 = 1i32;
                            l180 = l175;
                            l181 = l176;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 28usize, l180, l181, host)?;
                            l182 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l183 = s_i32_0;
                            ops::i32_store8(vm, 0, l183, 0u32, l179)?;
                            ops::i32_store(vm, 0, l183, 4u32, l182)?;
                            s_i32_0 = l183;
                        } else {
                            l184 = 0i32;
                            l185 = 0i64;
                            l186 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l187 = s_i32_0;
                            ops::i64_store(vm, 0, l187, 0u32, l185)?;
                            ops::i64_store(vm, 0, l187, 8u32, l186)?;
                            l188 = l187;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l189 = s_i32_0;
                            ops::i32_store8(vm, 0, l189, 0u32, l184)?;
                            ops::i32_store(vm, 0, l189, 4u32, l188)?;
                            s_i32_0 = l189;
                        }
                    }
                    l190 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l190, 0u32)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l190, 4u32)?;
                            l191 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l166, 0u32)?;
                            l192 = s_i32_0;
                            l193 = l191;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l192, l193, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 85i32, host)?;
                                    l194 = s_i32_0;
                                    ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
                                    ops::i32_store(vm, 0, l194, 4u32, 69i32)?;
                                    ops::i32_store(vm, 0, l194, 8u32, 69i32)?;
                                    ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l194, 16u32, 8026576111581163081i64)?;
                                    ops::i64_store(vm, 0, l194, 24u32, 4909051611330737507i64)?;
                                    ops::i64_store(vm, 0, l194, 32u32, 7597607967075475555i64)?;
                                    ops::i64_store(vm, 0, l194, 40u32, 7234299854336630894i64)?;
                                    ops::i64_store(vm, 0, l194, 48u32, 7311146993687011443i64)?;
                                    ops::i64_store(vm, 0, l194, 56u32, 2334102031857971232i64)?;
                                    ops::i64_store(vm, 0, l194, 64u32, 7431059667674167635i64)?;
                                    ops::i64_store(vm, 0, l194, 72u32, 7020675452145525106i64)?;
                                    ops::i32_store8(vm, 0, l194, 80u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l194, 81u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l194, 82u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l194, 83u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l194, 84u32, 116i32)?;
                                    l195 = l194;
                                    let __t6 = l195;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t6);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l196 = l95;
                    s_i64_0 = ops::i64_load(vm, 0, l166, 8u32)?;
                    l197 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
                    l198 = s_i64_0;
                    l199 = l197;
                    l200 = l198;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l199, l200, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l201 = l198;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l196, host)?;
                            l202 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l201, l202, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_25: {
                        if s_i32_0 != 0 {
                            l203 = 1i32;
                            l204 = l196;
                            l205 = l197;
                            l206 = l198;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 22usize, l204, l205, l206, host)?;
                            l207 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l208 = s_i32_0;
                            ops::i32_store8(vm, 0, l208, 0u32, l203)?;
                            ops::i32_store(vm, 0, l208, 4u32, l207)?;
                            s_i32_0 = l208;
                        } else {
                            l209 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l210 = s_i32_0;
                            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
                            ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
                            l211 = l210;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l212 = s_i32_0;
                            ops::i32_store8(vm, 0, l212, 0u32, l209)?;
                            ops::i32_store(vm, 0, l212, 4u32, l211)?;
                            s_i32_0 = l212;
                        }
                    }
                    l213 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l213, 0u32)?;
                    'blk_26: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l213, 4u32)?;
                            l214 = s_i32_0;
                            l215 = l214;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l215, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l216 = s_i32_0;
                            ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
                            ops::i32_store(vm, 0, l216, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l216, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
                            s_i32_0 = l216;
                        }
                    }
                    l95 = s_i32_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
                    l217 = s_i32_0;
                    l218 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l217, l218, host)?;
                    'blk_27: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 75i32, host)?;
                            l219 = s_i32_0;
                            ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
                            ops::i32_store(vm, 0, l219, 4u32, 59i32)?;
                            ops::i32_store(vm, 0, l219, 8u32, 59i32)?;
                            ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l219, 16u32, 2334106421097295433i64)?;
                            ops::i64_store(vm, 0, l219, 24u32, 2334956330749617516i64)?;
                            ops::i64_store(vm, 0, l219, 32u32, 8315162648046563419i64)?;
                            ops::i64_store(vm, 0, l219, 40u32, 7957695015410037347i64)?;
                            ops::i64_store(vm, 0, l219, 48u32, 7306080439996325981i64)?;
                            ops::i64_store(vm, 0, l219, 56u32, 2338605601487156256i64)?;
                            ops::i64_store(vm, 0, l219, 64u32, 7887319652481655620i64)?;
                            ops::i32_store8(vm, 0, l219, 72u32, 101i32)?;
                            ops::i32_store8(vm, 0, l219, 73u32, 110i32)?;
                            ops::i32_store8(vm, 0, l219, 74u32, 116i32)?;
                            l220 = l219;
                            let __t7 = l220;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t7);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l163, 8u32)?;
                            l221 = s_i32_0;
                            l222 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l223 = s_i32_0;
                            ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
                            ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
                            l224 = l223;
                            l225 = l221;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l226 = s_i32_0;
                            ops::i32_store(vm, 0, l226, 0u32, l222)?;
                            ops::i32_store(vm, 0, l226, 4u32, l224)?;
                            ops::i32_store(vm, 0, l226, 8u32, l225)?;
                            l227 = l226;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l227));
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
            vm.deduct_1(host)?;
            l228 = s_i64_0;
            l229 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l228, l229, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 78i32, host)?;
                    l230 = s_i32_0;
                    ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
                    ops::i32_store(vm, 0, l230, 4u32, 62i32)?;
                    ops::i32_store(vm, 0, l230, 8u32, 62i32)?;
                    ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l230, 16u32, 4909051572709908820i64)?;
                    ops::i64_store(vm, 0, l230, 24u32, 7308626840223228003i64)?;
                    ops::i64_store(vm, 0, l230, 32u32, 7022359143660942446i64)?;
                    ops::i64_store(vm, 0, l230, 40u32, 8749489599638892137i64)?;
                    ops::i64_store(vm, 0, l230, 48u32, 7232620925712097568i64)?;
                    ops::i64_store(vm, 0, l230, 56u32, 7598822069473866597i64)?;
                    ops::i64_store(vm, 0, l230, 64u32, 7935452968665509487i64)?;
                    ops::i32_store8(vm, 0, l230, 72u32, 111i32)?;
                    ops::i32_store8(vm, 0, l230, 73u32, 32i32)?;
                    ops::i32_store8(vm, 0, l230, 74u32, 98i32)?;
                    ops::i32_store8(vm, 0, l230, 75u32, 111i32)?;
                    ops::i32_store8(vm, 0, l230, 76u32, 100i32)?;
                    ops::i32_store8(vm, 0, l230, 77u32, 121i32)?;
                    l231 = l230;
                    let __t8 = l231;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t8);
                } else {
                }
            }
        } else {
        }
    }
    l232 = l95;
    l233 = 0i64;
    l234 = 1114112i64;
    l235 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l236 = s_i32_0;
    ops::i64_store(vm, 0, l236, 0u32, l234)?;
    ops::i64_store(vm, 0, l236, 8u32, l235)?;
    l237 = l236;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l232, l233, l237, host)?;
    l238 = s_i32_0;
    l239 = l238;
    l240 = 1116039i64;
    l241 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l242 = s_i32_0;
    ops::i64_store(vm, 0, l242, 0u32, l240)?;
    ops::i64_store(vm, 0, l242, 8u32, l241)?;
    l243 = l242;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l239, l243, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l244 = l95;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l244, host)?;
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l245 = l1;
            l246 = l95;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l245, l246, host)?;
            l247 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l247, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_31: {
                if s_i32_0 != 0 {
                    l248 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l249 = s_i32_0;
                    ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
                    ops::i32_store(vm, 0, l249, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
                    l250 = l249;
                    s_i32_0 = ops::i32_load(vm, 0, l247, 8u32)?;
                    l251 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l252 = s_i32_0;
                    ops::i32_store(vm, 0, l252, 0u32, l248)?;
                    ops::i32_store(vm, 0, l252, 4u32, l250)?;
                    ops::i32_store(vm, 0, l252, 8u32, l251)?;
                    l253 = l252;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l253));
                } else {
                }
            }
            l254 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l247, 8u32)?;
            l255 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l256 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
            ops::i32_store(vm, 0, l256, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l256, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
            l257 = l256;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l258 = s_i32_0;
            ops::i32_store(vm, 0, l258, 0u32, l254)?;
            ops::i32_store(vm, 0, l258, 4u32, l255)?;
            ops::i32_store(vm, 0, l258, 8u32, l257)?;
            l259 = l258;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l259));
        } else {
        }
    }
    l260 = l238;
    l261 = 1116039i64;
    l262 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l263 = s_i32_0;
    ops::i64_store(vm, 0, l263, 0u32, l261)?;
    ops::i64_store(vm, 0, l263, 8u32, l262)?;
    l264 = l263;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l260, l264, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            l265 = l1;
            l266 = l238;
            l267 = 1116039i64;
            l268 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l269 = s_i32_0;
            ops::i64_store(vm, 0, l269, 0u32, l267)?;
            ops::i64_store(vm, 0, l269, 8u32, l268)?;
            l270 = l269;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l265, l266, l270, host)?;
            l271 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l271, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l271, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    l272 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l273 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l273, 0u32, ops::i32_add(l273, 16i32))?;
                    ops::i32_store(vm, 0, l273, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l273, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l273, 12u32, 1i32)?;
                    l274 = l273;
                    s_i32_0 = ops::i32_load(vm, 0, l271, 8u32)?;
                    l275 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l276 = s_i32_0;
                    ops::i32_store(vm, 0, l276, 0u32, l272)?;
                    ops::i32_store(vm, 0, l276, 4u32, l274)?;
                    ops::i32_store(vm, 0, l276, 8u32, l275)?;
                    l277 = l276;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l277));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l271, 5u32)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    l278 = l1;
                    l279 = l95;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l278, l279, host)?;
                    l280 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l280, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            l281 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l282 = s_i32_0;
                            ops::i32_store(vm, 0, l282, 0u32, ops::i32_add(l282, 16i32))?;
                            ops::i32_store(vm, 0, l282, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l282, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l282, 12u32, 1i32)?;
                            l283 = l282;
                            s_i32_0 = ops::i32_load(vm, 0, l280, 8u32)?;
                            l284 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l285 = s_i32_0;
                            ops::i32_store(vm, 0, l285, 0u32, l281)?;
                            ops::i32_store(vm, 0, l285, 4u32, l283)?;
                            ops::i32_store(vm, 0, l285, 8u32, l284)?;
                            l286 = l285;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l286));
                        } else {
                        }
                    }
                    l287 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l280, 8u32)?;
                    l288 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l289 = s_i32_0;
                    ops::i32_store(vm, 0, l289, 0u32, ops::i32_add(l289, 16i32))?;
                    ops::i32_store(vm, 0, l289, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l289, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l289, 12u32, 1i32)?;
                    l290 = l289;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l291 = s_i32_0;
                    ops::i32_store(vm, 0, l291, 0u32, l287)?;
                    ops::i32_store(vm, 0, l291, 4u32, l288)?;
                    ops::i32_store(vm, 0, l291, 8u32, l290)?;
                    l292 = l291;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l292));
                } else {
                }
            }
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l95, host)?;
    l293 = s_i64_0;
    vm.deduct_1(host)?;
    l294 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l293, l294, host)?;
    'blk_36: {
        if s_i32_0 != 0 {
            l295 = l1;
            l296 = l238;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l295, l296, host)?;
            l297 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l297, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l297, 4u32)?;
            l298 = s_i32_0;
            l299 = 2i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l298, l299, host)?;
            'blk_37: {
                if s_i32_0 != 0 {
                    l300 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l301 = s_i32_0;
                    ops::i32_store(vm, 0, l301, 0u32, ops::i32_add(l301, 16i32))?;
                    ops::i32_store(vm, 0, l301, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l301, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l301, 12u32, 1i32)?;
                    l302 = l301;
                    s_i32_0 = ops::i32_load(vm, 0, l297, 8u32)?;
                    l303 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l304 = s_i32_0;
                    ops::i32_store(vm, 0, l304, 0u32, l300)?;
                    ops::i32_store(vm, 0, l304, 4u32, l302)?;
                    ops::i32_store(vm, 0, l304, 8u32, l303)?;
                    l305 = l304;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l305));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l297, 4u32)?;
            l306 = s_i32_0;
            l307 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l306, l307, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    l308 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l297, 8u32)?;
                    l309 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l308, l309, host)?;
                    l310 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l310, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    'blk_39: {
                        if s_i32_0 != 0 {
                            l311 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l312 = s_i32_0;
                            ops::i32_store(vm, 0, l312, 0u32, ops::i32_add(l312, 16i32))?;
                            ops::i32_store(vm, 0, l312, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l312, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l312, 12u32, 1i32)?;
                            l313 = l312;
                            s_i32_0 = ops::i32_load(vm, 0, l310, 8u32)?;
                            l314 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l315 = s_i32_0;
                            ops::i32_store(vm, 0, l315, 0u32, l311)?;
                            ops::i32_store(vm, 0, l315, 4u32, l313)?;
                            ops::i32_store(vm, 0, l315, 8u32, l314)?;
                            l316 = l315;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l316));
                        } else {
                        }
                    }
                    l317 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l310, 8u32)?;
                    l318 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l319 = s_i32_0;
                    ops::i32_store(vm, 0, l319, 0u32, ops::i32_add(l319, 16i32))?;
                    ops::i32_store(vm, 0, l319, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l319, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l319, 12u32, 1i32)?;
                    l320 = l319;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l321 = s_i32_0;
                    ops::i32_store(vm, 0, l321, 0u32, l317)?;
                    ops::i32_store(vm, 0, l321, 4u32, l318)?;
                    ops::i32_store(vm, 0, l321, 8u32, l320)?;
                    l322 = l321;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l322));
                } else {
                }
            }
        } else {
        }
    }
    l323 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l323, host)?;
    l324 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l324, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l324, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_40: {
        if s_i32_0 != 0 {
            l325 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l326 = s_i32_0;
            ops::i32_store(vm, 0, l326, 0u32, ops::i32_add(l326, 16i32))?;
            ops::i32_store(vm, 0, l326, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l326, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l326, 12u32, 1i32)?;
            l327 = l326;
            s_i32_0 = ops::i32_load(vm, 0, l324, 12u32)?;
            l328 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l329 = s_i32_0;
            ops::i32_store(vm, 0, l329, 0u32, l325)?;
            ops::i32_store(vm, 0, l329, 4u32, l327)?;
            ops::i32_store(vm, 0, l329, 8u32, l328)?;
            l330 = l329;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l330));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l324, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    l331 = s_i64_0;
    l332 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l331, l332, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 80i32, host)?;
            l333 = s_i32_0;
            ops::i32_store(vm, 0, l333, 0u32, ops::i32_add(l333, 16i32))?;
            ops::i32_store(vm, 0, l333, 4u32, 64i32)?;
            ops::i32_store(vm, 0, l333, 8u32, 64i32)?;
            ops::i32_store(vm, 0, l333, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l333, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l333, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l333, 32u32, 7309940799635019631i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l333, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l333, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l333, 56u32, 7310595060052031860i64)?;
            ops::i64_store(vm, 0, l333, 64u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l333, 72u32, 8390039475830484595i64)?;
            l334 = l333;
            let __t9 = l334;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t9);
        } else {
        }
    }
    l335 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 34usize, l335, host)?;
    l336 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l336, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l336, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_42: {
        if s_i32_0 != 0 {
            l337 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l338 = s_i32_0;
            ops::i32_store(vm, 0, l338, 0u32, ops::i32_add(l338, 16i32))?;
            ops::i32_store(vm, 0, l338, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l338, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 12u32, 1i32)?;
            l339 = l338;
            s_i32_0 = ops::i32_load(vm, 0, l336, 12u32)?;
            l340 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l341 = s_i32_0;
            ops::i32_store(vm, 0, l341, 0u32, l337)?;
            ops::i32_store(vm, 0, l341, 4u32, l339)?;
            ops::i32_store(vm, 0, l341, 8u32, l340)?;
            l342 = l341;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l342));
        } else {
        }
    }
    l343 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l336, 8u32)?;
    l344 = s_i32_0;
    l345 = l238;
    l346 = 1116039i64;
    l347 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l348 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l348, 0u32, l346)?;
    ops::i64_store(vm, 0, l348, 8u32, l347)?;
    l349 = l348;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 35usize, l343, l344, l345, l349, host)?;
    l350 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l350, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l350, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_43: {
        if s_i32_0 != 0 {
            l351 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l352 = s_i32_0;
            ops::i32_store(vm, 0, l352, 0u32, ops::i32_add(l352, 16i32))?;
            ops::i32_store(vm, 0, l352, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l352, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l352, 12u32, 1i32)?;
            l353 = l352;
            s_i32_0 = ops::i32_load(vm, 0, l350, 12u32)?;
            l354 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l355 = s_i32_0;
            ops::i32_store(vm, 0, l355, 0u32, l351)?;
            ops::i32_store(vm, 0, l355, 4u32, l353)?;
            ops::i32_store(vm, 0, l355, 8u32, l354)?;
            l356 = l355;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l356));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l350, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    l357 = s_i64_0;
    l358 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l357, l358, host)?;
    'blk_44: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 83i32, host)?;
            l359 = s_i32_0;
            ops::i32_store(vm, 0, l359, 0u32, ops::i32_add(l359, 16i32))?;
            ops::i32_store(vm, 0, l359, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l359, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l359, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l359, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l359, 24u32, 8243124909658808421i64)?;
            ops::i64_store(vm, 0, l359, 32u32, 8391736016636110196i64)?;
            ops::i64_store(vm, 0, l359, 40u32, 7142834830620061289i64)?;
            ops::i64_store(vm, 0, l359, 48u32, 8462094514329837928i64)?;
            ops::i64_store(vm, 0, l359, 56u32, 8742366960238486638i64)?;
            ops::i64_store(vm, 0, l359, 64u32, 7021788157996004467i64)?;
            ops::i64_store(vm, 0, l359, 72u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l359, 80u32, 104i32)?;
            ops::i32_store8(vm, 0, l359, 81u32, 111i32)?;
            ops::i32_store8(vm, 0, l359, 82u32, 116i32)?;
            l360 = l359;
            let __t10 = l360;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t10);
        } else {
        }
    }
    l361 = l95;
    s_i32_0 = ops::i32_load(vm, 0, l350, 8u32)?;
    l362 = s_i32_0;
    l363 = l362;
    s_i32_0 = ops::i32_load(vm, 0, l363, 0u32)?;
    l364 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l363, 4u32)?;
    l365 = s_i32_0;
    l366 = 0i32;
    'blk_45: {
        'blk_46: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l366, l365) != 0 {
                break 'blk_45;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l364, ops::i32_mul(l366, 4i32)), 0u32)?;
            l367 = s_i32_0;
            'blk_47: {
                l368 = l361;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l368, host)?;
                l369 = s_i32_0;
                l370 = l369;
                l371 = 0i64;
                l372 = 1114112i64;
                l373 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l374 = s_i32_0;
                ops::i64_store(vm, 0, l374, 0u32, l372)?;
                ops::i64_store(vm, 0, l374, 8u32, l373)?;
                l375 = l374;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l370, l371, l375, host)?;
                l376 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l367, 12u32)?;
                l377 = s_i32_0;
                l378 = 1116039i64;
                l379 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l380 = s_i32_0;
                ops::i64_store(vm, 0, l380, 0u32, l378)?;
                ops::i64_store(vm, 0, l380, 8u32, l379)?;
                l381 = l380;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l377, l381, host)?;
                l382 = s_i32_0;
                l383 = l376;
                l384 = 1116304i64;
                l385 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l386 = s_i32_0;
                ops::i64_store(vm, 0, l386, 0u32, l384)?;
                ops::i64_store(vm, 0, l386, 8u32, l385)?;
                l387 = l386;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l383, l387, host)?;
                l388 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l367, 8u32)?;
                l389 = s_i32_0;
                l390 = 1116333i64;
                l391 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l392 = s_i32_0;
                ops::i64_store(vm, 0, l392, 0u32, l390)?;
                ops::i64_store(vm, 0, l392, 8u32, l391)?;
                l393 = l392;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l389, l393, host)?;
                l394 = s_i32_0;
                l395 = l376;
                l396 = 1116333i64;
                l397 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                l398 = s_i32_0;
                ops::i64_store(vm, 0, l398, 0u32, l396)?;
                ops::i64_store(vm, 0, l398, 8u32, l397)?;
                l399 = l398;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l395, l399, host)?;
                'blk_48: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l400 = l376;
                        l401 = 1116304i64;
                        l402 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l403 = s_i32_0;
                        ops::i64_store(vm, 0, l403, 0u32, l401)?;
                        ops::i64_store(vm, 0, l403, 8u32, l402)?;
                        l404 = l403;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l400, l404, host)?;
                    }
                }
                l405 = s_i32_0;
                l406 = l361;
                'blk_49: {
                    if l382 != 0 {
                        s_i32_0 = l388;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_50: {
                    if s_i32_0 != 0 {
                        l407 = l1;
                        l408 = l361;
                        l409 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l407, l408, l409, host)?;
                        l410 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l410, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l410, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_51: {
                            if s_i32_0 != 0 {
                                l411 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l412 = s_i32_0;
                                ops::i32_store(vm, 0, l412, 0u32, ops::i32_add(l412, 16i32))?;
                                ops::i32_store(vm, 0, l412, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l412, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l412, 12u32, 1i32)?;
                                l413 = l412;
                                s_i32_0 = ops::i32_load(vm, 0, l410, 8u32)?;
                                l414 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l415 = s_i32_0;
                                ops::i32_store(vm, 0, l415, 0u32, l411)?;
                                ops::i32_store(vm, 0, l415, 4u32, l413)?;
                                ops::i32_store(vm, 0, l415, 8u32, l414)?;
                                l416 = l415;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l416));
                            } else {
                            }
                        }
                        l417 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l410, 8u32)?;
                        l418 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 37usize, l417, l418, host)?;
                        l419 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l419, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l419, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_52: {
                            if s_i32_0 != 0 {
                                l420 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l421 = s_i32_0;
                                ops::i32_store(vm, 0, l421, 0u32, ops::i32_add(l421, 16i32))?;
                                ops::i32_store(vm, 0, l421, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l421, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l421, 12u32, 1i32)?;
                                l422 = l421;
                                s_i32_0 = ops::i32_load(vm, 0, l419, 8u32)?;
                                l423 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l424 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l424, 0u32, l420)?;
                                ops::i32_store(vm, 0, l424, 4u32, l422)?;
                                ops::i32_store(vm, 0, l424, 8u32, l423)?;
                                l425 = l424;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l425));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l419, 8u32)?;
                        l406 = s_i32_0;
                    } else {
                        'blk_53: {
                            if l394 != 0 {
                                s_i32_0 = l405;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_54: {
                            if s_i32_0 != 0 {
                                l426 = l1;
                                l427 = l361;
                                l428 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l426, l427, l428, host)?;
                                l429 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l429, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l429, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                'blk_55: {
                                    if s_i32_0 != 0 {
                                        l430 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l431 = s_i32_0;
                                        ops::i32_store(vm, 0, l431, 0u32, ops::i32_add(l431, 16i32))?;
                                        ops::i32_store(vm, 0, l431, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l431, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l431, 12u32, 1i32)?;
                                        l432 = l431;
                                        s_i32_0 = ops::i32_load(vm, 0, l429, 8u32)?;
                                        l433 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                        l434 = s_i32_0;
                                        ops::i32_store(vm, 0, l434, 0u32, l430)?;
                                        ops::i32_store(vm, 0, l434, 4u32, l432)?;
                                        ops::i32_store(vm, 0, l434, 8u32, l433)?;
                                        l435 = l434;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l435));
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l429, 8u32)?;
                                l406 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l367, 17u32)?;
                l436 = s_i32_0;
                l437 = 0i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l436, l437, host)?;
                'blk_56: {
                    if s_i32_0 != 0 {
                        l438 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l367, 20u32)?;
                        l439 = s_i32_0;
                        l440 = l406;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l438, l439, l440, host)?;
                        l441 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l441, 0u32)?;
                        l1 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l441, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_57: {
                            if s_i32_0 != 0 {
                                l442 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l443 = s_i32_0;
                                ops::i32_store(vm, 0, l443, 0u32, ops::i32_add(l443, 16i32))?;
                                ops::i32_store(vm, 0, l443, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l443, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l443, 12u32, 1i32)?;
                                l444 = l443;
                                s_i32_0 = ops::i32_load(vm, 0, l441, 8u32)?;
                                l445 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l446 = s_i32_0;
                                ops::i32_store(vm, 0, l446, 0u32, l442)?;
                                ops::i32_store(vm, 0, l446, 4u32, l444)?;
                                ops::i32_store(vm, 0, l446, 8u32, l445)?;
                                l447 = l446;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l447));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l441, 8u32)?;
                        l361 = s_i32_0;
                    } else {
                        l449 = l1;
                        l450 = 1i32;
                        l451 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l452 = s_i32_0;
                        ops::i32_store(vm, 0, l452, 0u32, ops::i32_add(l452, 16i32))?;
                        vm.deduct_1(host)?;
                        ops::i32_store(vm, 0, l452, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l452, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l452, 12u32, 1i32)?;
                        l453 = l452;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                        l454 = s_i32_0;
                        ops::i32_store(vm, 0, l454, 0u32, l449)?;
                        ops::i32_store8(vm, 0, l454, 4u32, l450)?;
                        ops::i32_store8(vm, 0, l454, 5u32, l451)?;
                        ops::i32_store(vm, 0, l454, 8u32, l453)?;
                        l448 = l454;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l456 = s_i32_0;
                        ops::i32_store(vm, 0, l456, 0u32, ops::i32_add(l456, 16i32))?;
                        ops::i32_store(vm, 0, l456, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l456, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l456, 12u32, 1i32)?;
                        l455 = l456;
                        s_i32_0 = ops::i32_load(vm, 0, l336, 8u32)?;
                        l457 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l457, 0u32)?;
                        l458 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l457, 4u32)?;
                        l459 = s_i32_0;
                        l460 = 0i32;
                        'blk_58: {
                            'blk_59: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l460, l459) != 0 {
                                    break 'blk_58;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l458, ops::i32_mul(l460, 4i32)), 0u32)?;
                                l461 = s_i32_0;
                                'blk_60: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l461, 17u32)?;
                                    l462 = s_i32_0;
                                    l463 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 33usize, l462, l463, host)?;
                                    'blk_61: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l461, 8u32)?;
                                            l464 = s_i32_0;
                                            l465 = 1116304i64;
                                            l466 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l467 = s_i32_0;
                                            ops::i64_store(vm, 0, l467, 0u32, l465)?;
                                            ops::i64_store(vm, 0, l467, 8u32, l466)?;
                                            l468 = l467;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l464, l468, host)?;
                                            'blk_62: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l461, 12u32)?;
                                                    l469 = s_i32_0;
                                                    l470 = 1116039i64;
                                                    l471 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l472 = s_i32_0;
                                                    ops::i64_store(vm, 0, l472, 0u32, l470)?;
                                                    ops::i64_store(vm, 0, l472, 8u32, l471)?;
                                                    l473 = l472;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l469, l473, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_63: {
                                        if s_i32_0 != 0 {
                                            l474 = l1;
                                            l475 = 1i32;
                                            l476 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l477 = s_i32_0;
                                            ops::i32_store(vm, 0, l477, 0u32, ops::i32_add(l477, 16i32))?;
                                            ops::i32_store(vm, 0, l477, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l477, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l477, 12u32, 1i32)?;
                                            l478 = l477;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                            l479 = s_i32_0;
                                            ops::i32_store(vm, 0, l479, 0u32, l474)?;
                                            ops::i32_store8(vm, 0, l479, 4u32, l475)?;
                                            ops::i32_store8(vm, 0, l479, 5u32, l476)?;
                                            ops::i32_store(vm, 0, l479, 8u32, l478)?;
                                            l448 = l479;
                                            s_i32_0 = ops::i32_load(vm, 0, l461, 20u32)?;
                                            l455 = s_i32_0;
                                            break 'blk_58;
                                        } else {
                                        }
                                    }
                                }
                                l460 = ops::i32_add(l460, 1i32);
                                continue 'blk_59;
                                break 'blk_59;
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l448, 5u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_64: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 81i32, host)?;
                                l480 = s_i32_0;
                                ops::i32_store(vm, 0, l480, 0u32, ops::i32_add(l480, 16i32))?;
                                ops::i32_store(vm, 0, l480, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l480, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l480, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l480, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l480, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l480, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l480, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l480, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l480, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l480, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l480, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l480, 80u32, 116i32)?;
                                l481 = l480;
                                let __t11 = l481;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t11);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l367, 0u32)?;
                        l482 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l482, host)?;
                        l483 = s_i32_0;
                        l484 = l1;
                        l485 = l483;
                        l486 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l484, l485, l486, host)?;
                        l487 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l487, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l487, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_65: {
                            if s_i32_0 != 0 {
                                l488 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l489 = s_i32_0;
                                ops::i32_store(vm, 0, l489, 0u32, ops::i32_add(l489, 16i32))?;
                                ops::i32_store(vm, 0, l489, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l489, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l489, 12u32, 1i32)?;
                                l490 = l489;
                                s_i32_0 = ops::i32_load(vm, 0, l487, 8u32)?;
                                l491 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l492 = s_i32_0;
                                ops::i32_store(vm, 0, l492, 0u32, l488)?;
                                ops::i32_store(vm, 0, l492, 4u32, l490)?;
                                ops::i32_store(vm, 0, l492, 8u32, l491)?;
                                l493 = l492;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l493));
                            } else {
                            }
                        }
                        l494 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l487, 8u32)?;
                        l495 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 37usize, l494, l495, host)?;
                        l496 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l496, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l496, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_66: {
                            if s_i32_0 != 0 {
                                l497 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l498 = s_i32_0;
                                ops::i32_store(vm, 0, l498, 0u32, ops::i32_add(l498, 16i32))?;
                                ops::i32_store(vm, 0, l498, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l498, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l498, 12u32, 1i32)?;
                                l499 = l498;
                                s_i32_0 = ops::i32_load(vm, 0, l496, 8u32)?;
                                l500 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l501 = s_i32_0;
                                ops::i32_store(vm, 0, l501, 0u32, l497)?;
                                ops::i32_store(vm, 0, l501, 4u32, l499)?;
                                ops::i32_store(vm, 0, l501, 8u32, l500)?;
                                l502 = l501;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l502));
                            } else {
                            }
                        }
                        l503 = l1;
                        l504 = l455;
                        s_i32_0 = ops::i32_load(vm, 0, l496, 8u32)?;
                        l505 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l503, l504, l505, host)?;
                        l506 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l506, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l506, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_67: {
                            if s_i32_0 != 0 {
                                l507 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l508 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l508, 0u32, ops::i32_add(l508, 16i32))?;
                                ops::i32_store(vm, 0, l508, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l508, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l508, 12u32, 1i32)?;
                                l509 = l508;
                                s_i32_0 = ops::i32_load(vm, 0, l506, 8u32)?;
                                l510 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l511 = s_i32_0;
                                ops::i32_store(vm, 0, l511, 0u32, l507)?;
                                ops::i32_store(vm, 0, l511, 4u32, l509)?;
                                ops::i32_store(vm, 0, l511, 8u32, l510)?;
                                l512 = l511;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l512));
                            } else {
                            }
                        }
                        l513 = l1;
                        s_i32_0 = ops::i32_load(vm, 0, l506, 8u32)?;
                        l514 = s_i32_0;
                        l515 = l406;
                        vm.deduct_1(host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 38usize, l513, l514, l515, host)?;
                        l516 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l516, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l516, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        'blk_68: {
                            if s_i32_0 != 0 {
                                l517 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l518 = s_i32_0;
                                ops::i32_store(vm, 0, l518, 0u32, ops::i32_add(l518, 16i32))?;
                                ops::i32_store(vm, 0, l518, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l518, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l518, 12u32, 1i32)?;
                                l519 = l518;
                                s_i32_0 = ops::i32_load(vm, 0, l516, 8u32)?;
                                l520 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                l521 = s_i32_0;
                                ops::i32_store(vm, 0, l521, 0u32, l517)?;
                                ops::i32_store(vm, 0, l521, 4u32, l519)?;
                                ops::i32_store(vm, 0, l521, 8u32, l520)?;
                                l522 = l521;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l522));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l516, 8u32)?;
                        l361 = s_i32_0;
                    }
                }
            }
            l366 = ops::i32_add(l366, 1i32);
            continue 'blk_46;
            break 'blk_46;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l361, host)?;
    l523 = s_i64_0;
    l524 = l523;
    l525 = 2i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l524, l525, host)?;
    'blk_69: {
        if s_i32_0 != 0 {
            l526 = l361;
            l527 = 0i64;
            l528 = 1114112i64;
            l529 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l530 = s_i32_0;
            ops::i64_store(vm, 0, l530, 0u32, l528)?;
            ops::i64_store(vm, 0, l530, 8u32, l529)?;
            l531 = l530;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l526, l527, l531, host)?;
            l532 = s_i32_0;
            l533 = 1116039i64;
            l534 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l535 = s_i32_0;
            ops::i64_store(vm, 0, l535, 0u32, l533)?;
            ops::i64_store(vm, 0, l535, 8u32, l534)?;
            l536 = l535;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l532, l536, host)?;
            'blk_70: {
                if s_i32_0 != 0 {
                    l537 = l361;
                    l538 = l523;
                    l539 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 40usize, l538, l539, host)?;
                    l540 = s_i64_0;
                    l541 = 1114112i64;
                    l542 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l543 = s_i32_0;
                    ops::i64_store(vm, 0, l543, 0u32, l541)?;
                    ops::i64_store(vm, 0, l543, 8u32, l542)?;
                    l544 = l543;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l537, l540, l544, host)?;
                    l545 = s_i32_0;
                    l546 = 1116040i64;
                    l547 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l548 = s_i32_0;
                    ops::i64_store(vm, 0, l548, 0u32, l546)?;
                    ops::i64_store(vm, 0, l548, 8u32, l547)?;
                    l549 = l548;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l545, l549, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_71: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l550 = l361;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l550, host)?;
        }
    }
    l551 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l551, host)?;
    'blk_72: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 87i32, host)?;
            l552 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l552, 0u32, ops::i32_add(l552, 16i32))?;
            ops::i32_store(vm, 0, l552, 4u32, 71i32)?;
            ops::i32_store(vm, 0, l552, 8u32, 71i32)?;
            ops::i32_store(vm, 0, l552, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l552, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l552, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l552, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l552, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l552, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l552, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l552, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l552, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l552, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l552, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l552, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l552, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l552, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l552, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l552, 86u32, 41i32)?;
            l553 = l552;
            let __t12 = l553;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t12);
        } else {
        }
    }
    l554 = l1;
    l555 = l361;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l554, l555, host)?;
    l556 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l556, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    'blk_73: {
        if s_i32_0 != 0 {
            l557 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l558 = s_i32_0;
            ops::i32_store(vm, 0, l558, 0u32, ops::i32_add(l558, 16i32))?;
            ops::i32_store(vm, 0, l558, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l558, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l558, 12u32, 1i32)?;
            l559 = l558;
            s_i32_0 = ops::i32_load(vm, 0, l556, 8u32)?;
            l560 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l561 = s_i32_0;
            ops::i32_store(vm, 0, l561, 0u32, l557)?;
            ops::i32_store(vm, 0, l561, 4u32, l559)?;
            ops::i32_store(vm, 0, l561, 8u32, l560)?;
            l562 = l561;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l562));
        } else {
        }
    }
    l563 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l556, 8u32)?;
    l564 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l565 = s_i32_0;
    ops::i32_store(vm, 0, l565, 0u32, ops::i32_add(l565, 16i32))?;
    ops::i32_store(vm, 0, l565, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l565, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l565, 12u32, 1i32)?;
    l566 = l565;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l567 = s_i32_0;
    ops::i32_store(vm, 0, l567, 0u32, l563)?;
    ops::i32_store(vm, 0, l567, 4u32, l564)?;
    ops::i32_store(vm, 0, l567, 8u32, l566)?;
    l568 = l567;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l568));
    }

    #[inline(never)]
    pub fn f_d00db0a278bc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d00db0a278bc_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_71db92f83d00_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            let __t0 = l5;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
    }

    #[inline(never)]
    pub fn f_71db92f83d00(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_71db92f83d00_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_aabcda189c19(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
    ops::i32_store(vm, 0, 8i32, 0u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    ops::i32_store(vm, 0, 12i32, 0u32, s_i32_1)?;
    vm.enter_call()?;
    let __call_res = { vm.sync_fast_budget(); let __cap_res = host.request_capability(vm); vm.rearm_fast_budget(); __cap_res };
    vm.exit_call();
    __call_res?;
    s_i32_0 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, l2)?;
    ops::i32_store(vm, 0, l1, 4u32, l3)?;
    ops::i32_store(vm, 0, l1, 8u32, l3)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_1384c6a496fd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    return Ok(ops::i32_add(l0, l1));
    }

    #[inline(never)]
    pub fn f_099770479295(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    return Ok(ops::i32_and(ops::i32_add(l0, l1), 255i32));
    }

    #[inline(never)]
    pub fn f_f6b96251c404(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_gt_u(l1, 2147417856i64) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l2 = ops::i32_wrap_i64(l1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, ops::i32_add(16i32, l2), host)?;
    l3 = s_i32_0;
    l4 = ops::i32_add(l3, 16i32);
    'blk_2: {
        if ops::i32_gt_u(l2, 0i32) != 0 {
            vm.memory_fill(0, l4, ops::i32_and(l0, 255i32), l2, host)?;
        }
    }
    ops::i32_store(vm, 0, l3, 0u32, l4)?;
    ops::i32_store(vm, 0, l3, 4u32, l2)?;
    ops::i32_store(vm, 0, l3, 8u32, l2)?;
    ops::i32_store(vm, 0, l3, 12u32, 0i32)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_fe5c7a30c8e1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i64 = 0i64;
    let mut l236: i64 = 0i64;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    l4 = l3;
    l5 = 4096i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l6 = s_i64_0;
    l8 = l3;
    l9 = l6;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l8, l9, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l7 = s_i32_0;
    l10 = l0;
    l11 = 0i32;
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l12 = l15;
    l16 = 0i32;
    l17 = 0i32;
    l18 = 0i32;
    l20 = 1114112i64;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l19 = l22;
    l23 = 0i32;
    l24 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l25 = l24;
            l26 = l3;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l27 = l1;
            l28 = l24;
            l29 = 1114112i64;
            l30 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l27, l28, l32, host)?;
            l33 = s_i32_0;
            l34 = l33;
            l35 = 1114367i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l34, l38, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l39 = l7;
                    l40 = l33;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l39, l40, host)?;
                    l41 = l24;
                    l42 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l41, l42, host)?;
                    l43 = s_i64_0;
                    l44 = l43;
                    l45 = l3;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l44, l45, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l46 = l1;
                            l47 = l43;
                            l48 = 1114112i64;
                            l49 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l50 = s_i32_0;
                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l46, l47, l51, host)?;
                            l52 = s_i32_0;
                            l53 = l7;
                            l54 = l52;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l53, l54, host)?;
                            l19 = l52;
                            l23 = 1i32;
                            l55 = l43;
                            l56 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l55, l56, host)?;
                            l24 = s_i64_0;
                        } else {
                            l19 = l33;
                            l23 = 1i32;
                            l24 = l43;
                        }
                    }
                    continue 'blk_3;
                } else {
                }
            }
            'blk_6: {
                if l11 != 0 {
                    l57 = l33;
                    l58 = l12;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l57, l58, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l11 = 0i32;
                            l59 = l7;
                            l60 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l59, l60, host)?;
                            l19 = l33;
                        } else {
                            l61 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l61, host)?;
                            l62 = s_i32_0;
                            l63 = l62;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l63, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l64 = l2;
                                    l65 = l62;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l64, l65, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l66 = l10;
                                    l67 = l62;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l66, l67, host)?;
                                    l68 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                                    l69 = s_i32_0;
                                    l70 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l69, l70, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l71 = l68;
                                            return Ok(l71);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                                    l72 = s_i32_0;
                                    l73 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l72, l73, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                                            l74 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l74, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            l75 = l7;
                                            s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                                            l76 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l75, l76, host)?;
                                            l19 = l33;
                                            l23 = 1i32;
                                            l77 = l24;
                                            l78 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l77, l78, host)?;
                                            l24 = s_i64_0;
                                            continue 'blk_3;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l79 = l7;
                            l80 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l79, l80, host)?;
                            l19 = l33;
                        }
                    }
                    l23 = 1i32;
                    l81 = l24;
                    l82 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l81, l82, host)?;
                    l24 = s_i64_0;
                    continue 'blk_3;
                } else {
                }
            }
            'blk_13: {
                if l16 != 0 {
                    l83 = l33;
                    l84 = 1114383i64;
                    l85 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    l87 = l86;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l83, l87, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l16 = 0i32;
                            vm.deduct_1(host)?;
                            l88 = l7;
                            l89 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l88, l89, host)?;
                            l19 = l33;
                        } else {
                            l90 = l33;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l90, host)?;
                            l91 = s_i32_0;
                            l92 = l91;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l92, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    l93 = l2;
                                    l94 = l91;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l93, l94, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l95 = l10;
                                    l96 = l91;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l95, l96, host)?;
                                    l97 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                                    l98 = s_i32_0;
                                    l99 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l98, l99, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l100 = l97;
                                            return Ok(l100);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                                    l101 = s_i32_0;
                                    l102 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l101, l102, host)?;
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                                            l103 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l103, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            l104 = l7;
                                            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                                            l105 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l104, l105, host)?;
                                            l19 = l33;
                                            l23 = 1i32;
                                            l106 = l24;
                                            l107 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l106, l107, host)?;
                                            l24 = s_i64_0;
                                            continue 'blk_3;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l108 = l7;
                            l109 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l108, l109, host)?;
                            l19 = l33;
                        }
                    }
                    l23 = 1i32;
                    l110 = l24;
                    l111 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l110, l111, host)?;
                    l24 = s_i64_0;
                    continue 'blk_3;
                } else {
                }
            }
            'blk_20: {
                if l17 != 0 {
                    l112 = l33;
                    l113 = 1114373i64;
                    l114 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i64_store(vm, 0, l115, 0u32, l113)?;
                    ops::i64_store(vm, 0, l115, 8u32, l114)?;
                    l116 = l115;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l112, l116, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            l17 = 0i32;
                            l18 = 0i32;
                            l117 = l7;
                            l118 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l117, l118, host)?;
                            l19 = l33;
                        } else {
                            vm.deduct_1(host)?;
                            l119 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l119, host)?;
                            l120 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l18, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    l121 = l120;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l121, host)?;
                                    'blk_23: {
                                        if s_i32_0 != 0 {
                                            l122 = l2;
                                            l123 = l120;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l122, l123, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l23, host)?;
                                                    'blk_25: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l124 = l19;
                                                            l125 = 1114728i64;
                                                            l126 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l127 = s_i32_0;
                                                            ops::i64_store(vm, 0, l127, 0u32, l125)?;
                                                            ops::i64_store(vm, 0, l127, 8u32, l126)?;
                                                            l128 = l127;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l124, l128, host)?;
                                                            'blk_26: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l129 = l19;
                                                                    l130 = 1114752i64;
                                                                    l131 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l132 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l132, 0u32, l130)?;
                                                                    ops::i64_store(vm, 0, l132, 8u32, l131)?;
                                                                    l133 = l132;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l129, l133, host)?;
                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l134 = s_i32_0;
                            'blk_27: {
                                if l134 != 0 {
                                    l135 = l10;
                                    l136 = l120;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l135, l136, host)?;
                                    l137 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l137, 0u32)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                    l138 = s_i32_0;
                                    l139 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l138, l139, host)?;
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            l140 = l137;
                                            return Ok(l140);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                    l141 = s_i32_0;
                                    l142 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l141, l142, host)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l137, 8u32)?;
                                            l143 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l143, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            l144 = l7;
                                            s_i32_0 = ops::i32_load(vm, 0, l137, 8u32)?;
                                            l145 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l144, l145, host)?;
                                            l19 = l33;
                                            l23 = 1i32;
                                            l146 = l24;
                                            l147 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l146, l147, host)?;
                                            l24 = s_i64_0;
                                            continue 'blk_3;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l148 = l7;
                            l149 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l148, l149, host)?;
                            l19 = l33;
                        }
                    }
                    l23 = 1i32;
                    l150 = l24;
                    l151 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l150, l151, host)?;
                    l24 = s_i64_0;
                    continue 'blk_3;
                } else {
                }
            }
            l152 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l152, host)?;
            'blk_31: {
                if s_i32_0 != 0 {
                    l11 = 1i32;
                    l153 = 1114360i64;
                    l154 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l155 = s_i32_0;
                    ops::i64_store(vm, 0, l155, 0u32, l153)?;
                    ops::i64_store(vm, 0, l155, 8u32, l154)?;
                    l12 = l155;
                    vm.deduct_1(host)?;
                    l156 = l7;
                    l157 = l33;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l156, l157, host)?;
                    l19 = l33;
                } else {
                    l158 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l158, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            l11 = 1i32;
                            l159 = 1114363i64;
                            l160 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l161 = s_i32_0;
                            ops::i64_store(vm, 0, l161, 0u32, l159)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l161, 8u32, l160)?;
                            l12 = l161;
                            l162 = l7;
                            l163 = l33;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l162, l163, host)?;
                            l19 = l33;
                        } else {
                            l164 = l33;
                            l165 = 1114382i64;
                            l166 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l167 = s_i32_0;
                            ops::i64_store(vm, 0, l167, 0u32, l165)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l167, 8u32, l166)?;
                            l168 = l167;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l164, l168, host)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    l16 = 1i32;
                                    l169 = l7;
                                    l170 = l33;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l169, l170, host)?;
                                    l19 = l33;
                                } else {
                                    l171 = l33;
                                    l172 = 1114372i64;
                                    l173 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l174 = s_i32_0;
                                    ops::i64_store(vm, 0, l174, 0u32, l172)?;
                                    ops::i64_store(vm, 0, l174, 8u32, l173)?;
                                    l175 = l174;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l171, l175, host)?;
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l17 = 1i32;
                                            l176 = l1;
                                            l177 = l24;
                                            l178 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l177, l178, host)?;
                                            l179 = s_i64_0;
                                            l180 = 1114112i64;
                                            l181 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l182 = s_i32_0;
                                            ops::i64_store(vm, 0, l182, 0u32, l180)?;
                                            ops::i64_store(vm, 0, l182, 8u32, l181)?;
                                            l183 = l182;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l176, l179, l183, host)?;
                                            l184 = s_i32_0;
                                            l185 = l1;
                                            l186 = l24;
                                            l187 = 2i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l186, l187, host)?;
                                            l188 = s_i64_0;
                                            l189 = 1114112i64;
                                            l190 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l191 = s_i32_0;
                                            ops::i64_store(vm, 0, l191, 0u32, l189)?;
                                            ops::i64_store(vm, 0, l191, 8u32, l190)?;
                                            l192 = l191;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l185, l188, l192, host)?;
                                            l193 = s_i32_0;
                                            l194 = l184;
                                            l195 = 1114752i64;
                                            l196 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                            l197 = s_i32_0;
                                            ops::i64_store(vm, 0, l197, 0u32, l195)?;
                                            ops::i64_store(vm, 0, l197, 8u32, l196)?;
                                            l198 = l197;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l194, l198, host)?;
                                            'blk_35: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l199 = l184;
                                                    l200 = 1114374i64;
                                                    l201 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l202 = s_i32_0;
                                                    ops::i64_store(vm, 0, l202, 0u32, l200)?;
                                                    ops::i64_store(vm, 0, l202, 8u32, l201)?;
                                                    l203 = l202;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l199, l203, host)?;
                                                    'blk_36: {
                                                        if s_i32_0 != 0 {
                                                            l204 = l193;
                                                            l205 = 1114752i64;
                                                            l206 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l207 = s_i32_0;
                                                            ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                                            ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                                            l208 = l207;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l204, l208, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                            l18 = s_i32_0;
                                            l209 = l7;
                                            l210 = l33;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l209, l210, host)?;
                                            l19 = l33;
                                        } else {
                                            l211 = l33;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l211, host)?;
                                            l212 = s_i32_0;
                                            l213 = l212;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l213, host)?;
                                            'blk_37: {
                                                if s_i32_0 != 0 {
                                                    l214 = l2;
                                                    l215 = l212;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l214, l215, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                                    'blk_38: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l23, host)?;
                                                            'blk_39: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l216 = l19;
                                                                    l217 = 1114728i64;
                                                                    l218 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l219 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l219, 0u32, l217)?;
                                                                    ops::i64_store(vm, 0, l219, 8u32, l218)?;
                                                                    l220 = l219;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l216, l220, host)?;
                                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            l221 = s_i32_0;
                                            'blk_40: {
                                                if l221 != 0 {
                                                    l222 = l10;
                                                    l223 = l212;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l222, l223, host)?;
                                                    l224 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l224, 0u32)?;
                                                    l10 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l224, 4u32)?;
                                                    l225 = s_i32_0;
                                                    l226 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l225, l226, host)?;
                                                    'blk_41: {
                                                        if s_i32_0 != 0 {
                                                            l227 = l224;
                                                            return Ok(l227);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l224, 4u32)?;
                                                    l228 = s_i32_0;
                                                    l229 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l228, l229, host)?;
                                                    'blk_42: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l224, 8u32)?;
                                                            l230 = s_i32_0;
                                                            l231 = l230;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l231, host)?;
                                                            'blk_43: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l232 = l230;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l232, host)?;
                                                                }
                                                            }
                                                            'blk_44: {
                                                                if s_i32_0 != 0 {
                                                                    l233 = l7;
                                                                    l234 = l230;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l233, l234, host)?;
                                                                    l19 = l33;
                                                                    l23 = 1i32;
                                                                    l235 = l24;
                                                                    l236 = 1i64;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l235, l236, host)?;
                                                                    l24 = s_i64_0;
                                                                    continue 'blk_3;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            l237 = l7;
                                            l238 = l33;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l237, l238, host)?;
                                            l19 = l33;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l23 = 1i32;
            l239 = l24;
            l240 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l239, l240, host)?;
            l24 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l241 = l10;
    l242 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l7, host)?;
    l243 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l244 = s_i32_0;
    ops::i32_store(vm, 0, l244, 0u32, l241)?;
    ops::i32_store8(vm, 0, l244, 4u32, l242)?;
    ops::i32_store(vm, 0, l244, 8u32, l243)?;
    l245 = l244;
    return Ok(l245);
    }

    #[inline(never)]
    pub fn f_74c741759708(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i64 = 0i64;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i64 = 0i64;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i64 = 0i64;
    let mut l272: i64 = 0i64;
    let mut l273: i32 = 0i32;
    let mut l274: i64 = 0i64;
    let mut l275: i64 = 0i64;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i64 = 0i64;
    let mut l280: i64 = 0i64;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i64 = 0i64;
    let mut l291: i64 = 0i64;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i64 = 0i64;
    let mut l296: i64 = 0i64;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i64 = 0i64;
    let mut l302: i64 = 0i64;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i64 = 0i64;
    let mut l308: i64 = 0i64;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i64 = 0i64;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i64 = 0i64;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i64 = 0i64;
    let mut l350: i64 = 0i64;
    let mut l351: i32 = 0i32;
    let mut l352: i64 = 0i64;
    let mut l353: i64 = 0i64;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i64 = 0i64;
    let mut l358: i64 = 0i64;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i64 = 0i64;
    let mut l362: i64 = 0i64;
    let mut l363: i32 = 0i32;
    let mut l364: i64 = 0i64;
    let mut l365: i64 = 0i64;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i64 = 0i64;
    let mut l370: i64 = 0i64;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i64 = 0i64;
    let mut l374: i64 = 0i64;
    let mut l375: i64 = 0i64;
    let mut l376: i64 = 0i64;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i64 = 0i64;
    let mut l380: i64 = 0i64;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i32 = 0i32;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    l6 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l7 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l8 = s_i64_0;
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l10 = l9;
            l11 = l8;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l12 = l1;
            l13 = l9;
            l14 = 1114112i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l12, l13, l17, host)?;
            l18 = s_i32_0;
            l19 = l18;
            l20 = 1114367i64;
            l21 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l19, l23, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l24 = l7;
                    l25 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l24, l25, host)?;
                    l26 = l9;
                    l27 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l26, l27, host)?;
                    l28 = s_i64_0;
                    l29 = l28;
                    l30 = l8;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l29, l30, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l31 = l7;
                            l32 = l1;
                            l33 = l28;
                            l34 = 1114112i64;
                            l35 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l36 = s_i32_0;
                            ops::i64_store(vm, 0, l36, 0u32, l34)?;
                            ops::i64_store(vm, 0, l36, 8u32, l35)?;
                            l37 = l36;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l32, l33, l37, host)?;
                            l38 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l31, l38, host)?;
                            l39 = l28;
                            l40 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l39, l40, host)?;
                            l9 = s_i64_0;
                        } else {
                            l9 = l28;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l41 = l18;
            l42 = 1114315i64;
            l43 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i64_store(vm, 0, l44, 0u32, l42)?;
            ops::i64_store(vm, 0, l44, 8u32, l43)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l41, l45, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l46 = l7;
                    l47 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l46, l47, host)?;
                    l48 = l9;
                    l49 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l48, l49, host)?;
                    l9 = s_i64_0;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            l50 = l9;
                            l51 = l8;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l50, l51, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_6;
                            }
                            l52 = l1;
                            l53 = l9;
                            l54 = 1114112i64;
                            l55 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i64_store(vm, 0, l56, 0u32, l54)?;
                            ops::i64_store(vm, 0, l56, 8u32, l55)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l52, l53, l57, host)?;
                            l58 = s_i32_0;
                            l59 = l7;
                            l60 = l58;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l59, l60, host)?;
                            l61 = l9;
                            l62 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l61, l62, host)?;
                            l9 = s_i64_0;
                            l63 = l58;
                            l64 = 1114316i64;
                            l65 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l66 = s_i32_0;
                            ops::i64_store(vm, 0, l66, 0u32, l64)?;
                            ops::i64_store(vm, 0, l66, 8u32, l65)?;
                            l67 = l66;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l63, l67, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    break 'blk_6;
                                } else {
                                }
                            }
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l68 = l18;
            l69 = 1114118i64;
            l70 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i64_store(vm, 0, l71, 0u32, l69)?;
            ops::i64_store(vm, 0, l71, 8u32, l70)?;
            l72 = l71;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l68, l72, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l73 = l7;
                    l74 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l73, l74, host)?;
                    l75 = l9;
                    l76 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l75, l76, host)?;
                    l9 = s_i64_0;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            l77 = l9;
                            l78 = l8;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l77, l78, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_10;
                            }
                            l79 = l1;
                            l80 = l9;
                            l81 = 1114112i64;
                            l82 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i64_store(vm, 0, l83, 0u32, l81)?;
                            ops::i64_store(vm, 0, l83, 8u32, l82)?;
                            l84 = l83;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l79, l80, l84, host)?;
                            l85 = s_i32_0;
                            l86 = l7;
                            l87 = l85;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l86, l87, host)?;
                            l88 = l9;
                            l89 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l88, l89, host)?;
                            l9 = s_i64_0;
                            l90 = l85;
                            l91 = 1114119i64;
                            l92 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l93 = s_i32_0;
                            ops::i64_store(vm, 0, l93, 0u32, l91)?;
                            ops::i64_store(vm, 0, l93, 8u32, l92)?;
                            l94 = l93;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l90, l94, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    break 'blk_10;
                                } else {
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l95 = l18;
            l96 = 1114382i64;
            l97 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i64_store(vm, 0, l98, 0u32, l96)?;
            ops::i64_store(vm, 0, l98, 8u32, l97)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l95, l99, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l100 = l7;
                    l101 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l100, l101, host)?;
                    l102 = l9;
                    l103 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l102, l103, host)?;
                    l9 = s_i64_0;
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            l104 = l9;
                            l105 = l8;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l104, l105, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_14;
                            }
                            l106 = l1;
                            l107 = l9;
                            l108 = 1114112i64;
                            l109 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i64_store(vm, 0, l110, 0u32, l108)?;
                            ops::i64_store(vm, 0, l110, 8u32, l109)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l106, l107, l111, host)?;
                            l112 = s_i32_0;
                            l113 = l112;
                            l114 = 1114367i64;
                            l115 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l116 = s_i32_0;
                            ops::i64_store(vm, 0, l116, 0u32, l114)?;
                            ops::i64_store(vm, 0, l116, 8u32, l115)?;
                            l117 = l116;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l113, l117, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l118 = l7;
                                    l119 = l112;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l118, l119, host)?;
                                    l120 = l9;
                                    l121 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l120, l121, host)?;
                                    l122 = s_i64_0;
                                    l123 = l122;
                                    l124 = l8;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l123, l124, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l125 = l7;
                                            l126 = l1;
                                            l127 = l122;
                                            l128 = 1114112i64;
                                            l129 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l130 = s_i32_0;
                                            ops::i64_store(vm, 0, l130, 0u32, l128)?;
                                            ops::i64_store(vm, 0, l130, 8u32, l129)?;
                                            l131 = l130;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l126, l127, l131, host)?;
                                            l132 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l125, l132, host)?;
                                            l133 = l122;
                                            l134 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l133, l134, host)?;
                                            l9 = s_i64_0;
                                        } else {
                                            l9 = l122;
                                        }
                                    }
                                    continue 'blk_15;
                                } else {
                                }
                            }
                            l135 = l7;
                            l136 = l112;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l135, l136, host)?;
                            l137 = l9;
                            l138 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l137, l138, host)?;
                            l9 = s_i64_0;
                            l139 = l112;
                            l140 = 1114383i64;
                            l141 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l142 = s_i32_0;
                            ops::i64_store(vm, 0, l142, 0u32, l140)?;
                            ops::i64_store(vm, 0, l142, 8u32, l141)?;
                            l143 = l142;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l139, l143, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    break 'blk_14;
                                } else {
                                }
                            }
                            continue 'blk_15;
                            break 'blk_15;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l144 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l144, host)?;
            l145 = s_i32_0;
            l146 = l145;
            l147 = 1114111i64;
            l148 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l149 = s_i32_0;
            ops::i64_store(vm, 0, l149, 0u32, l147)?;
            ops::i64_store(vm, 0, l149, 8u32, l148)?;
            l150 = l149;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l146, l150, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l151 = l7;
                    l152 = l18;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l151, l152, host)?;
                    l153 = l9;
                    l154 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l153, l154, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            l155 = l145;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l155, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    l156 = l3;
                    l157 = l145;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l156, l157, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            l158 = l5;
                            l159 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 47i32, host)?;
                            l160 = s_i32_0;
                            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                            ops::i32_store(vm, 0, l160, 4u32, 31i32)?;
                            ops::i32_store(vm, 0, l160, 8u32, 31i32)?;
                            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l160, 16u32, 8675375877181372739i64)?;
                            ops::i64_store(vm, 0, l160, 24u32, 2334956330750468464i64)?;
                            ops::i64_store(vm, 0, l160, 32u32, 4708267568373264999i64)?;
                            ops::i32_store8(vm, 0, l160, 40u32, 83i32)?;
                            ops::i32_store8(vm, 0, l160, 41u32, 77i32)?;
                            ops::i32_store8(vm, 0, l160, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l160, 43u32, 110i32)?;
                            ops::i32_store8(vm, 0, l160, 44u32, 111i32)?;
                            ops::i32_store8(vm, 0, l160, 45u32, 100i32)?;
                            ops::i32_store8(vm, 0, l160, 46u32, 101i32)?;
                            l161 = l160;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l161, host)?;
                            l162 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l163 = s_i32_0;
                            ops::i32_store(vm, 0, l163, 0u32, l158)?;
                            ops::i32_store8(vm, 0, l163, 4u32, l159)?;
                            ops::i32_store(vm, 0, l163, 8u32, l162)?;
                            l164 = l163;
                            return Ok(l164);
                        } else {
                        }
                    }
                    l165 = l5;
                    l166 = l145;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l165, l166, host)?;
                    l167 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l167, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l167, 4u32)?;
                    l168 = s_i32_0;
                    l169 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l168, l169, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l170 = l5;
                            l171 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l167, 8u32)?;
                            l172 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l173 = s_i32_0;
                            ops::i32_store(vm, 0, l173, 0u32, l170)?;
                            ops::i32_store8(vm, 0, l173, 4u32, l171)?;
                            ops::i32_store(vm, 0, l173, 8u32, l172)?;
                            l174 = l173;
                            return Ok(l174);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l167, 4u32)?;
                    l175 = s_i32_0;
                    l176 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l175, l176, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l177 = l5;
                            l178 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 54i32, host)?;
                            l179 = s_i32_0;
                            ops::i32_store(vm, 0, l179, 0u32, ops::i32_add(l179, 16i32))?;
                            ops::i32_store(vm, 0, l179, 4u32, 38i32)?;
                            ops::i32_store(vm, 0, l179, 8u32, 38i32)?;
                            ops::i32_store(vm, 0, l179, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l179, 16u32, 4708267568373264967i64)?;
                            ops::i64_store(vm, 0, l179, 24u32, 2334382411613228371i64)?;
                            ops::i64_store(vm, 0, l179, 32u32, 7598543892943762281i64)?;
                            ops::i64_store(vm, 0, l179, 40u32, 7955925892589447022i64)?;
                            ops::i32_store8(vm, 0, l179, 48u32, 97i32)?;
                            ops::i32_store8(vm, 0, l179, 49u32, 99i32)?;
                            ops::i32_store8(vm, 0, l179, 50u32, 116i32)?;
                            ops::i32_store8(vm, 0, l179, 51u32, 105i32)?;
                            ops::i32_store8(vm, 0, l179, 52u32, 118i32)?;
                            ops::i32_store8(vm, 0, l179, 53u32, 101i32)?;
                            l180 = l179;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l180, host)?;
                            l181 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l182 = s_i32_0;
                            ops::i32_store(vm, 0, l182, 0u32, l177)?;
                            ops::i32_store8(vm, 0, l182, 4u32, l178)?;
                            ops::i32_store(vm, 0, l182, 8u32, l181)?;
                            l183 = l182;
                            return Ok(l183);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l167, 8u32)?;
                    l184 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l184, host)?;
                    l185 = s_i64_0;
                    l186 = 3i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l185, l186, host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l187 = l184;
                            l188 = 0i64;
                            l189 = 1114112i64;
                            l190 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l191 = s_i32_0;
                            ops::i64_store(vm, 0, l191, 0u32, l189)?;
                            ops::i64_store(vm, 0, l191, 8u32, l190)?;
                            l192 = l191;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l187, l188, l192, host)?;
                            l193 = s_i32_0;
                            l194 = 1114698i64;
                            l195 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l196 = s_i32_0;
                            ops::i64_store(vm, 0, l196, 0u32, l194)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l196, 8u32, l195)?;
                            l197 = l196;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l193, l197, host)?;
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    l198 = l184;
                                    l199 = 1i64;
                                    l200 = 1114112i64;
                                    l201 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l202 = s_i32_0;
                                    ops::i64_store(vm, 0, l202, 0u32, l200)?;
                                    ops::i64_store(vm, 0, l202, 8u32, l201)?;
                                    l203 = l202;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l198, l199, l203, host)?;
                                    l204 = s_i32_0;
                                    l205 = 1114727i64;
                                    l206 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l207 = s_i32_0;
                                    ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                    ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                    l208 = l207;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l204, l208, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l209 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l211 = s_i32_0;
                    ops::i32_store(vm, 0, l211, 0u32, ops::i32_add(l211, 16i32))?;
                    ops::i32_store(vm, 0, l211, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l211, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l211, 12u32, 1i32)?;
                    l210 = l211;
                    l213 = l3;
                    l214 = l145;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l213, l214, host)?;
                    l212 = s_i32_0;
                    l215 = l4;
                    'blk_26: {
                        if l209 != 0 {
                            l216 = l4;
                            vm.deduct_1(host)?;
                            l217 = l145;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l216, l217, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l218 = l5;
                                    l219 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 59i32, host)?;
                                    l220 = s_i32_0;
                                    ops::i32_store(vm, 0, l220, 0u32, ops::i32_add(l220, 16i32))?;
                                    ops::i32_store(vm, 0, l220, 4u32, 43i32)?;
                                    ops::i32_store(vm, 0, l220, 8u32, 43i32)?;
                                    ops::i32_store(vm, 0, l220, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l220, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l220, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l220, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l220, 40u32, 8388363798446099795i64)?;
                                    ops::i64_store(vm, 0, l220, 48u32, 7526766700062253177i64)?;
                                    ops::i32_store8(vm, 0, l220, 56u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l220, 57u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l220, 58u32, 100i32)?;
                                    l221 = l220;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l221, host)?;
                                    l222 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l223 = s_i32_0;
                                    ops::i32_store(vm, 0, l223, 0u32, l218)?;
                                    ops::i32_store8(vm, 0, l223, 4u32, l219)?;
                                    ops::i32_store(vm, 0, l223, 8u32, l222)?;
                                    l224 = l223;
                                    return Ok(l224);
                                } else {
                                }
                            }
                            l225 = l4;
                            l226 = l145;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l225, l226, host)?;
                            l215 = s_i32_0;
                            l227 = l5;
                            l228 = l18;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l227, l228, host)?;
                            l229 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l229, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l229, 4u32)?;
                            l230 = s_i32_0;
                            l231 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l230, l231, host)?;
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    l232 = l5;
                                    l233 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l229, 8u32)?;
                                    l234 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l235 = s_i32_0;
                                    ops::i32_store(vm, 0, l235, 0u32, l232)?;
                                    ops::i32_store8(vm, 0, l235, 4u32, l233)?;
                                    ops::i32_store(vm, 0, l235, 8u32, l234)?;
                                    l236 = l235;
                                    return Ok(l236);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l229, 4u32)?;
                            l237 = s_i32_0;
                            l238 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l237, l238, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    l239 = l5;
                                    l240 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 61i32, host)?;
                                    l241 = s_i32_0;
                                    ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                                    ops::i32_store(vm, 0, l241, 4u32, 45i32)?;
                                    ops::i32_store(vm, 0, l241, 8u32, 45i32)?;
                                    ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l241, 16u32, 7954799949753971271i64)?;
                                    ops::i64_store(vm, 0, l241, 24u32, 8314040875788560756i64)?;
                                    ops::i64_store(vm, 0, l241, 32u32, 7598807740088020512i64)?;
                                    ops::i64_store(vm, 0, l241, 40u32, 2327608122520135030i64)?;
                                    ops::i64_store(vm, 0, l241, 48u32, 8317990652099126628i64)?;
                                    ops::i32_store8(vm, 0, l241, 56u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l241, 57u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l241, 58u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l241, 59u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l241, 60u32, 110i32)?;
                                    l242 = l241;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l242, host)?;
                                    l243 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l244 = s_i32_0;
                                    ops::i32_store(vm, 0, l244, 0u32, l239)?;
                                    ops::i32_store8(vm, 0, l244, 4u32, l240)?;
                                    ops::i32_store(vm, 0, l244, 8u32, l243)?;
                                    l245 = l244;
                                    return Ok(l245);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l229, 8u32)?;
                            l210 = s_i32_0;
                        } else {
                            l246 = l5;
                            vm.deduct_1(host)?;
                            l247 = l184;
                            l248 = l145;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l249 = s_i32_0;
                            ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
                            ops::i32_store(vm, 0, l249, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l249, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l249, 16u32, l248)?;
                            l250 = l249;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 20usize, l246, l247, l250, host)?;
                            l251 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l251, 4u32)?;
                            l252 = s_i32_0;
                            l253 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l252, l253, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l254 = l5;
                                    l255 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 8u32)?;
                                    l256 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l257 = s_i32_0;
                                    ops::i32_store(vm, 0, l257, 0u32, l254)?;
                                    ops::i32_store8(vm, 0, l257, 4u32, l255)?;
                                    ops::i32_store(vm, 0, l257, 8u32, l256)?;
                                    l258 = l257;
                                    return Ok(l258);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l251, 8u32)?;
                            l210 = s_i32_0;
                        }
                    }
                    l259 = l210;
                    l260 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l259, l260, host)?;
                    l261 = s_i32_0;
                    l262 = l5;
                    l263 = l261;
                    l264 = l6;
                    l265 = l212;
                    l266 = l215;
                    vm.enter_call()?;
                    let __call_res = Self::f_74c741759708(vm, dispatch, g_map, c_map, l262, l263, l264, l265, l266, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l267 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l267, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l267, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            l268 = l267;
                            return Ok(l268);
                        } else {
                        }
                    }
                    l269 = l7;
                    s_i32_0 = ops::i32_load(vm, 0, l267, 8u32)?;
                    l270 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l269, l270, host)?;
                    l271 = l9;
                    l272 = 1i64;
                    vm.deduct_1(host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l271, l272, host)?;
                    l9 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l273 = l145;
            l274 = 1114112i64;
            l275 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l276 = s_i32_0;
            ops::i64_store(vm, 0, l276, 0u32, l274)?;
            ops::i64_store(vm, 0, l276, 8u32, l275)?;
            l277 = l276;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l273, l277, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    l278 = l145;
                    l279 = 8589934592i64;
                    l280 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l281 = s_i32_0;
                    ops::i64_store(vm, 0, l281, 0u32, l279)?;
                    ops::i64_store(vm, 0, l281, 8u32, l280)?;
                    l282 = l281;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l278, l282, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    l283 = l145;
                    l284 = 2228223i64;
                    l285 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l286 = s_i32_0;
                    ops::i64_store(vm, 0, l286, 0u32, l284)?;
                    ops::i64_store(vm, 0, l286, 8u32, l285)?;
                    l287 = l286;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l283, l287, host)?;
                    l288 = s_i32_0;
                    l289 = l145;
                    l290 = 2228224i64;
                    l291 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l292 = s_i32_0;
                    ops::i64_store(vm, 0, l292, 0u32, l290)?;
                    ops::i64_store(vm, 0, l292, 8u32, l291)?;
                    l293 = l292;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, l289, l293, host)?;
                    'blk_34: {
                        if s_i32_0 != 0 {
                            l294 = l145;
                            l295 = 3342335i64;
                            l296 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l297 = s_i32_0;
                            ops::i64_store(vm, 0, l297, 0u32, l295)?;
                            ops::i64_store(vm, 0, l297, 8u32, l296)?;
                            l298 = l297;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l294, l298, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l299 = s_i32_0;
                    'blk_35: {
                        if l288 != 0 {
                            l300 = l145;
                            l301 = 1114112i64;
                            l302 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l303 = s_i32_0;
                            ops::i64_store(vm, 0, l303, 0u32, l301)?;
                            ops::i64_store(vm, 0, l303, 8u32, l302)?;
                            l304 = l303;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l300, l304, host)?;
                            l305 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, l305, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_37: {
                                if l299 != 0 {
                                    l306 = l145;
                                    l307 = 2228224i64;
                                    l308 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l309 = s_i32_0;
                                    ops::i64_store(vm, 0, l309, 0u32, l307)?;
                                    ops::i64_store(vm, 0, l309, 8u32, l308)?;
                                    l310 = l309;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l306, l310, host)?;
                                    l311 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, l311, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l312 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l312, host)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l313 = l4;
                            l314 = l145;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l313, l314, host)?;
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    l315 = l5;
                                    l316 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 52i32, host)?;
                                    l317 = s_i32_0;
                                    ops::i32_store(vm, 0, l317, 0u32, ops::i32_add(l317, 16i32))?;
                                    ops::i32_store(vm, 0, l317, 4u32, 36i32)?;
                                    ops::i32_store(vm, 0, l317, 8u32, 36i32)?;
                                    ops::i32_store(vm, 0, l317, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l317, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l317, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l317, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l317, 40u32, 8390891550143434067i64)?;
                                    ops::i32_store8(vm, 0, l317, 48u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l317, 49u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l317, 50u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l317, 51u32, 100i32)?;
                                    l318 = l317;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l318, host)?;
                                    l319 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l320 = s_i32_0;
                                    ops::i32_store(vm, 0, l320, 0u32, l315)?;
                                    ops::i32_store8(vm, 0, l320, 4u32, l316)?;
                                    ops::i32_store(vm, 0, l320, 8u32, l319)?;
                                    l321 = l320;
                                    return Ok(l321);
                                } else {
                                }
                            }
                            l322 = l5;
                            l323 = l18;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l322, l323, host)?;
                            l324 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l324, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l324, 4u32)?;
                            l325 = s_i32_0;
                            l326 = 2i32;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l325, l326, host)?;
                            'blk_40: {
                                if s_i32_0 != 0 {
                                    l327 = l5;
                                    l328 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l324, 8u32)?;
                                    l329 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l330 = s_i32_0;
                                    ops::i32_store(vm, 0, l330, 0u32, l327)?;
                                    ops::i32_store8(vm, 0, l330, 4u32, l328)?;
                                    ops::i32_store(vm, 0, l330, 8u32, l329)?;
                                    l331 = l330;
                                    return Ok(l331);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l324, 4u32)?;
                            l332 = s_i32_0;
                            l333 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l332, l333, host)?;
                            'blk_41: {
                                if s_i32_0 != 0 {
                                    l334 = l4;
                                    l335 = l145;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l334, l335, host)?;
                                    l336 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l324, 8u32)?;
                                    l337 = s_i32_0;
                                    l338 = l6;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l337, l338, host)?;
                                    l339 = s_i32_0;
                                    l340 = l5;
                                    l341 = l339;
                                    l342 = l6;
                                    l343 = l3;
                                    l344 = l336;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_74c741759708(vm, dispatch, g_map, c_map, l340, l341, l342, l343, l344, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l345 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l345, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l345, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
                                    'blk_42: {
                                        if s_i32_0 != 0 {
                                            l346 = l345;
                                            return Ok(l346);
                                        } else {
                                        }
                                    }
                                    l347 = l7;
                                    s_i32_0 = ops::i32_load(vm, 0, l345, 8u32)?;
                                    l348 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l347, l348, host)?;
                                    l349 = l9;
                                    l350 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l349, l350, host)?;
                                    l9 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l351 = l18;
            l352 = 1116039i64;
            l353 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l354 = s_i32_0;
            ops::i64_store(vm, 0, l354, 0u32, l352)?;
            ops::i64_store(vm, 0, l354, 8u32, l353)?;
            l355 = l354;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l351, l355, host)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l356 = l18;
                    l357 = 1114372i64;
                    l358 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l359 = s_i32_0;
                    ops::i64_store(vm, 0, l359, 0u32, l357)?;
                    ops::i64_store(vm, 0, l359, 8u32, l358)?;
                    l360 = l359;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l356, l360, host)?;
                }
            }
            'blk_44: {
                if s_i32_0 != 0 {
                    l361 = l6;
                    l362 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l361, l362, host)?;
                    l6 = s_i64_0;
                } else {
                    l363 = l18;
                    l364 = 1116040i64;
                    l365 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l366 = s_i32_0;
                    ops::i64_store(vm, 0, l366, 0u32, l364)?;
                    ops::i64_store(vm, 0, l366, 8u32, l365)?;
                    l367 = l366;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l363, l367, host)?;
                    'blk_45: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l368 = l18;
                            l369 = 1114373i64;
                            l370 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l371 = s_i32_0;
                            ops::i64_store(vm, 0, l371, 0u32, l369)?;
                            ops::i64_store(vm, 0, l371, 8u32, l370)?;
                            l372 = l371;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l368, l372, host)?;
                        }
                    }
                    'blk_46: {
                        if s_i32_0 != 0 {
                            l373 = l6;
                            l374 = 0i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 29usize, l373, l374, host)?;
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    vm.deduct_1(host)?;
                                    l375 = l6;
                                    l376 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 30usize, l375, l376, host)?;
                                    l6 = s_i64_0;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                }
            }
            vm.deduct_1(host)?;
            l377 = l7;
            l378 = l18;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l377, l378, host)?;
            l379 = l9;
            l380 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l379, l380, host)?;
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l381 = l5;
    l382 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, l7, host)?;
    l383 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l384 = s_i32_0;
    ops::i32_store(vm, 0, l384, 0u32, l381)?;
    ops::i32_store8(vm, 0, l384, 4u32, l382)?;
    ops::i32_store(vm, 0, l384, 8u32, l383)?;
    l385 = l384;
    return Ok(l385);
    }

    #[inline(never)]
    pub fn f_fd2b1eb2952d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    l8 = l0;
    l9 = l1;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    l12 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l14 = l13;
    let __t0 = l8;
    let __t1 = l9;
    let __t2 = l10;
    let __t3 = l12;
    let __t4 = l14;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_fd2b1eb2952d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_fd2b1eb2952d_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3a36235728f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l1, host)?;
    l5 = s_i32_0;
    l6 = l5;
    l7 = l0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l7, host)?;
    l8 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l9 = l8;
            l10 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l11 = l8;
            l12 = l11;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    l15 = l5;
                    l16 = l11;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l14)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i64;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = 0i64;
                    l25 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    l28 = 0i64;
                    l29 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    l32 = 0i64;
                    l33 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    l36 = 0i32;
                    l37 = 0i32;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l23)?;
                    ops::i32_store(vm, 0, l41, 4u32, l27)?;
                    ops::i32_store(vm, 0, l41, 8u32, l31)?;
                    ops::i32_store(vm, 0, l41, 12u32, l35)?;
                    ops::i32_store8(vm, 0, l41, 16u32, l36)?;
                    ops::i32_store8(vm, 0, l41, 17u32, l37)?;
                    ops::i32_store8(vm, 0, l41, 18u32, l38)?;
                    ops::i32_store(vm, 0, l41, 20u32, l40)?;
                    l42 = l41;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store8(vm, 0, l43, 0u32, l19)?;
                    ops::i32_store(vm, 0, l43, 4u32, l42)?;
                    s_i32_0 = l43;
                }
            }
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = l45;
                } else {
                    break 'blk_2;
                }
            }
            l46 = s_i32_0;
            l47 = l8;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    l48 = l47;
                    l49 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l48, l49, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_6;
                    }
                    l50 = l47;
                    l51 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l50, l51, host)?;
                    l52 = s_i64_0;
                    l53 = l52;
                    l54 = l53;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
                    l55 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l54, l55, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l56 = 1i32;
                            l57 = l5;
                            l58 = l53;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l57, l58, host)?;
                            l59 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store8(vm, 0, l60, 0u32, l56)?;
                            ops::i32_store(vm, 0, l60, 4u32, l59)?;
                            s_i32_0 = l60;
                        } else {
                            l61 = 0i32;
                            l62 = 0i64;
                            l63 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l64 = s_i32_0;
                            ops::i64_store(vm, 0, l64, 0u32, l62)?;
                            ops::i64_store(vm, 0, l64, 8u32, l63)?;
                            l65 = l64;
                            l66 = 0i64;
                            l67 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l68 = s_i32_0;
                            ops::i64_store(vm, 0, l68, 0u32, l66)?;
                            ops::i64_store(vm, 0, l68, 8u32, l67)?;
                            l69 = l68;
                            l70 = 0i64;
                            l71 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l72 = s_i32_0;
                            ops::i64_store(vm, 0, l72, 0u32, l70)?;
                            ops::i64_store(vm, 0, l72, 8u32, l71)?;
                            l73 = l72;
                            l74 = 0i64;
                            l75 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l76 = s_i32_0;
                            ops::i64_store(vm, 0, l76, 0u32, l74)?;
                            ops::i64_store(vm, 0, l76, 8u32, l75)?;
                            l77 = l76;
                            l78 = 0i32;
                            l79 = 0i32;
                            l80 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                            l82 = l81;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, l65)?;
                            ops::i32_store(vm, 0, l83, 4u32, l69)?;
                            ops::i32_store(vm, 0, l83, 8u32, l73)?;
                            ops::i32_store(vm, 0, l83, 12u32, l77)?;
                            ops::i32_store8(vm, 0, l83, 16u32, l78)?;
                            ops::i32_store8(vm, 0, l83, 17u32, l79)?;
                            ops::i32_store8(vm, 0, l83, 18u32, l80)?;
                            ops::i32_store(vm, 0, l83, 20u32, l82)?;
                            l84 = l83;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store8(vm, 0, l85, 0u32, l61)?;
                            ops::i32_store(vm, 0, l85, 4u32, l84)?;
                            s_i32_0 = l85;
                        }
                    }
                    l86 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                            l87 = s_i32_0;
                            s_i32_0 = l87;
                        } else {
                            break 'blk_6;
                        }
                    }
                    l88 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l46, 16u32)?;
                    l89 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 16u32)?;
                    l90 = s_i32_0;
                    'blk_10: {
                        if l89 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l90, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l91 = l89;
                            l92 = l90;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l91, l92, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                                    l93 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
                                    l94 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l93, l94, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l95 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l95, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                    l96 = l47;
                    l97 = l88;
                    l98 = l96;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
                    l99 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l98, l99, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l100 = l5;
                            l101 = l96;
                            l102 = l97;
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l100, l101, l102, host)?;
                            l103 = 1i32;
                            l104 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store8(vm, 0, l105, 0u32, l103)?;
                            ops::i32_store8(vm, 0, l105, 1u32, l104)?;
                            s_i32_0 = l105;
                        } else {
                            l106 = 0i32;
                            l107 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store8(vm, 0, l108, 0u32, l106)?;
                            ops::i32_store8(vm, 0, l108, 1u32, l107)?;
                            s_i32_0 = l108;
                        }
                    }
                    l109 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l109, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l109, 1u32)?;
                            l110 = s_i32_0;
                            break 'blk_6;
                        }
                    }
                    l47 = l52;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l111 = l47;
            l112 = l46;
            l113 = l111;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l5, host)?;
            l114 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l113, l114, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l115 = l5;
                    l116 = l111;
                    l117 = l112;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 14usize, l115, l116, l117, host)?;
                    l118 = 1i32;
                    l119 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store8(vm, 0, l120, 0u32, l118)?;
                    ops::i32_store8(vm, 0, l120, 1u32, l119)?;
                    s_i32_0 = l120;
                } else {
                    l121 = 0i32;
                    l122 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 4i32, host)?;
                    l123 = s_i32_0;
                    ops::i32_store8(vm, 0, l123, 0u32, l121)?;
                    ops::i32_store8(vm, 0, l123, 1u32, l122)?;
                    s_i32_0 = l123;
                }
            }
            l124 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l124, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l124, 1u32)?;
                    l125 = s_i32_0;
                    break 'blk_2;
                }
            }
            l126 = l8;
            l127 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l126, l127, host)?;
            l8 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l5, host)?;
    l128 = s_i32_0;
    return Ok(l128);
    }

    #[inline(never)]
    pub fn f_4712aea36f4d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 1i32;
    l3 = 1114696i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = 0i32;
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 1i32;
    l13 = 1114707i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l1, l2, l6, l7, l11, l12, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l19 = l18;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store(vm, 0, l24, 8u32, l22)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l27 = l28;
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    l31 = s_i32_0;
    l32 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l32, l31) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
            l33 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                l34 = s_i32_0;
                l35 = l34;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l35, host)?;
                l36 = s_i32_0;
                l37 = l27;
                l38 = l36;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l37, l38, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l39 = l27;
                l40 = l36;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l39, l40, host)?;
                l27 = s_i32_0;
                l41 = l18;
                l42 = l36;
                l43 = 1114392i64;
                l44 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l45 = s_i32_0;
                ops::i64_store(vm, 0, l45, 0u32, l43)?;
                ops::i64_store(vm, 0, l45, 8u32, l44)?;
                l46 = l45;
                l47 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l41, l42, l46, l47, host)?;
                l48 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l49 = l18;
                        l50 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l51 = s_i32_0;
                        ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                        ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                        l52 = l51;
                        s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                        l53 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l54 = s_i32_0;
                        ops::i32_store(vm, 0, l54, 0u32, l49)?;
                        ops::i32_store8(vm, 0, l54, 4u32, l50)?;
                        ops::i32_store(vm, 0, l54, 8u32, l52)?;
                        ops::i32_store(vm, 0, l54, 12u32, l53)?;
                        l55 = l54;
                        return Ok(l55);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l48, 5u32)?;
                l56 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l56, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l57 = l18;
                        l58 = l34;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l57, l58, host)?;
                        l59 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                        l18 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l60 = l18;
                                l61 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l62 = s_i32_0;
                                ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                                ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                                l63 = l62;
                                s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
                                l64 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l65 = s_i32_0;
                                ops::i32_store(vm, 0, l65, 0u32, l60)?;
                                ops::i32_store8(vm, 0, l65, 4u32, l61)?;
                                ops::i32_store(vm, 0, l65, 8u32, l63)?;
                                ops::i32_store(vm, 0, l65, 12u32, l64)?;
                                l66 = l65;
                                return Ok(l66);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l59, 5u32)?;
                        l56 = s_i32_0;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l56, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l67 = l18;
                l68 = 1i32;
                l69 = 1114722i64;
                l70 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l71 = s_i32_0;
                ops::i64_store(vm, 0, l71, 0u32, l69)?;
                ops::i64_store(vm, 0, l71, 8u32, l70)?;
                l72 = l71;
                l73 = 1i32;
                s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                l74 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l74, host)?;
                l75 = s_i32_0;
                l76 = 0i32;
                l77 = 1114112i64;
                l78 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l79 = s_i32_0;
                ops::i64_store(vm, 0, l79, 0u32, l77)?;
                ops::i64_store(vm, 0, l79, 8u32, l78)?;
                l80 = l79;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l67, l68, l72, l73, l75, l76, l80, host)?;
                l81 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l81, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l82 = l18;
                        l83 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l84 = s_i32_0;
                        vm.deduct_1(host)?;
                        ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                        ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                        l85 = l84;
                        s_i32_0 = ops::i32_load(vm, 0, l81, 12u32)?;
                        l86 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l87 = s_i32_0;
                        ops::i32_store(vm, 0, l87, 0u32, l82)?;
                        ops::i32_store8(vm, 0, l87, 4u32, l83)?;
                        ops::i32_store(vm, 0, l87, 8u32, l85)?;
                        ops::i32_store(vm, 0, l87, 12u32, l86)?;
                        l88 = l87;
                        return Ok(l88);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, s_i32_0, host)?;
                l89 = s_i64_0;
                l90 = 0i64;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l89, l90, host)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                l91 = s_i32_0;
                l92 = 0i64;
                l93 = l92;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l91, host)?;
                l94 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l93, l94, host)?;
                'blk_12: {
                    if s_i32_0 != 0 {
                        l95 = 1i32;
                        l96 = l91;
                        l97 = l92;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l96, l97, host)?;
                        l98 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l99 = s_i32_0;
                        ops::i32_store8(vm, 0, l99, 0u32, l95)?;
                        ops::i32_store(vm, 0, l99, 4u32, l98)?;
                        s_i32_0 = l99;
                    } else {
                        l100 = 0i32;
                        l101 = 0i64;
                        l102 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l103 = s_i32_0;
                        ops::i64_store(vm, 0, l103, 0u32, l101)?;
                        ops::i64_store(vm, 0, l103, 8u32, l102)?;
                        l104 = l103;
                        l105 = 0i64;
                        l106 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l107 = s_i32_0;
                        ops::i64_store(vm, 0, l107, 0u32, l105)?;
                        ops::i64_store(vm, 0, l107, 8u32, l106)?;
                        l108 = l107;
                        l109 = 0i64;
                        l110 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l111 = s_i32_0;
                        ops::i64_store(vm, 0, l111, 0u32, l109)?;
                        ops::i64_store(vm, 0, l111, 8u32, l110)?;
                        l112 = l111;
                        l113 = 0i64;
                        l114 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l115 = s_i32_0;
                        ops::i64_store(vm, 0, l115, 0u32, l113)?;
                        ops::i64_store(vm, 0, l115, 8u32, l114)?;
                        l116 = l115;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l117 = s_i32_0;
                        ops::i32_store(vm, 0, l117, 0u32, l104)?;
                        ops::i32_store(vm, 0, l117, 4u32, l108)?;
                        ops::i32_store(vm, 0, l117, 8u32, l112)?;
                        ops::i32_store(vm, 0, l117, 12u32, l116)?;
                        l118 = l117;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l119 = s_i32_0;
                        ops::i32_store8(vm, 0, l119, 0u32, l100)?;
                        ops::i32_store(vm, 0, l119, 4u32, l118)?;
                        s_i32_0 = l119;
                    }
                }
                l120 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l120, 0u32)?;
                'blk_13: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                        l121 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l121, 12u32)?;
                    } else {
                        break 'blk_4;
                    }
                }
                l122 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l122, host)?;
                l123 = s_i32_0;
                l124 = l123;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l124, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_14: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l125 = l18;
                l126 = l123;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l125, l126, host)?;
                l127 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
                l128 = s_i32_0;
                l129 = 2i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l128, l129, host)?;
                'blk_15: {
                    if s_i32_0 != 0 {
                        l130 = l18;
                        l131 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l132 = s_i32_0;
                        ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
                        ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
                        l133 = l132;
                        s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                        l134 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l135 = s_i32_0;
                        ops::i32_store(vm, 0, l135, 0u32, l130)?;
                        ops::i32_store8(vm, 0, l135, 4u32, l131)?;
                        ops::i32_store(vm, 0, l135, 8u32, l133)?;
                        ops::i32_store(vm, 0, l135, 12u32, l134)?;
                        l136 = l135;
                        return Ok(l136);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
                l137 = s_i32_0;
                l138 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l137, l138, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                l139 = s_i32_0;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l139, host)?;
                l140 = s_i64_0;
                l141 = 3i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l140, l141, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l142 = l139;
                        l143 = 0i64;
                        l144 = 1114112i64;
                        l145 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l146 = s_i32_0;
                        ops::i64_store(vm, 0, l146, 0u32, l144)?;
                        ops::i64_store(vm, 0, l146, 8u32, l145)?;
                        l147 = l146;
                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l142, l143, l147, host)?;
                        l148 = s_i32_0;
                        l149 = 1114414i64;
                        l150 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l151 = s_i32_0;
                        ops::i64_store(vm, 0, l151, 0u32, l149)?;
                        ops::i64_store(vm, 0, l151, 8u32, l150)?;
                        l152 = l151;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l148, l152, host)?;
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    }
                }
                'blk_18: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l153 = l139;
                l154 = 1i64;
                l155 = 1114112i64;
                l156 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l157 = s_i32_0;
                ops::i64_store(vm, 0, l157, 0u32, l155)?;
                ops::i64_store(vm, 0, l157, 8u32, l156)?;
                l158 = l157;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l153, l154, l158, host)?;
                l159 = s_i32_0;
                l160 = l139;
                l161 = 2i64;
                l162 = 1114112i64;
                l163 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l164 = s_i32_0;
                ops::i64_store(vm, 0, l164, 0u32, l162)?;
                vm.deduct_1(host)?;
                ops::i64_store(vm, 0, l164, 8u32, l163)?;
                l165 = l164;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l160, l161, l165, host)?;
                l166 = s_i32_0;
                l167 = l18;
                l168 = l34;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l167, l168, host)?;
                l169 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l169, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_19: {
                    if s_i32_0 != 0 {
                        l170 = l18;
                        l171 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l172 = s_i32_0;
                        ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                        ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                        l173 = l172;
                        s_i32_0 = ops::i32_load(vm, 0, l169, 8u32)?;
                        l174 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l175 = s_i32_0;
                        ops::i32_store(vm, 0, l175, 0u32, l170)?;
                        ops::i32_store8(vm, 0, l175, 4u32, l171)?;
                        ops::i32_store(vm, 0, l175, 8u32, l173)?;
                        ops::i32_store(vm, 0, l175, 12u32, l174)?;
                        l176 = l175;
                        return Ok(l176);
                    } else {
                    }
                }
                l177 = l26;
                l178 = l34;
                l179 = l36;
                l180 = l159;
                l181 = l166;
                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 5u32)?;
                l182 = s_i32_0;
                l183 = 0i32;
                l184 = 0i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l185 = s_i32_0;
                ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
                ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
                l186 = l185;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                l187 = s_i32_0;
                ops::i32_store(vm, 0, l187, 0u32, l178)?;
                ops::i32_store(vm, 0, l187, 4u32, l179)?;
                ops::i32_store(vm, 0, l187, 8u32, l180)?;
                ops::i32_store(vm, 0, l187, 12u32, l181)?;
                ops::i32_store8(vm, 0, l187, 16u32, l182)?;
                ops::i32_store8(vm, 0, l187, 17u32, l183)?;
                ops::i32_store8(vm, 0, l187, 18u32, l184)?;
                ops::i32_store(vm, 0, l187, 20u32, l186)?;
                l188 = l187;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 23usize, l177, l188, host)?;
            }
            l32 = ops::i32_add(l32, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l189 = l18;
    l190 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l26, host)?;
    l191 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l191, host)?;
    l192 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l193 = s_i32_0;
    ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
    ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
    l194 = l193;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l195 = s_i32_0;
    ops::i32_store(vm, 0, l195, 0u32, l189)?;
    ops::i32_store8(vm, 0, l195, 4u32, l190)?;
    ops::i32_store(vm, 0, l195, 8u32, l192)?;
    ops::i32_store(vm, 0, l195, 12u32, l194)?;
    l196 = l195;
    return Ok(l196);
    }

    #[inline(never)]
    pub fn f_e229ae929f4a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
    let mut l174: i64 = 0i64;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i64 = 0i64;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i64 = 0i64;
    let mut l223: i64 = 0i64;
    let mut l224: i64 = 0i64;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i64 = 0i64;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i64 = 0i64;
    let mut l236: i64 = 0i64;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i64 = 0i64;
    let mut l244: i64 = 0i64;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i64 = 0i64;
    let mut l289: i32 = 0i32;
    let mut l290: i64 = 0i64;
    let mut l291: i64 = 0i64;
    let mut l292: i64 = 0i64;
    let mut l293: i64 = 0i64;
    let mut l294: i64 = 0i64;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = s_i64_0;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l6)?;
            ops::i32_store8(vm, 0, l12, 4u32, l7)?;
            ops::i32_store(vm, 0, l12, 8u32, l9)?;
            ops::i32_store(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    l14 = l0;
    l15 = l14;
    l16 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l18 = l14;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l18)?;
            ops::i32_store8(vm, 0, l23, 4u32, l19)?;
            ops::i32_store(vm, 0, l23, 8u32, l21)?;
            ops::i32_store(vm, 0, l23, 12u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    l25 = l14;
    l26 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l25, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l28 = l14;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = ops::i32_load(vm, 0, l27, 12u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l28)?;
            ops::i32_store8(vm, 0, l33, 4u32, l29)?;
            ops::i32_store(vm, 0, l33, 8u32, l31)?;
            ops::i32_store(vm, 0, l33, 12u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 8i64, host)?;
    l36 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l38 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    l40 = l41;
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
    l44 = s_i32_0;
    l45 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l45, l44) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l43, ops::i32_mul(l45, 4i32)), 0u32)?;
            l46 = s_i32_0;
            'blk_6: {
                l47 = l37;
                l48 = l46;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l47, l48, host)?;
                l49 = l38;
                l50 = -1i64;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l49, l50, host)?;
                l51 = l39;
                l52 = -1i64;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l51, l52, host)?;
                l53 = l40;
                l54 = l46;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l53, l54, host)?;
                l40 = s_i32_0;
            }
            l45 = ops::i32_add(l45, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l55 = 0i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            l56 = l55;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l37, host)?;
            l57 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l56, l57, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_7;
            }
            l58 = l55;
            l59 = l58;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l37, host)?;
            l60 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l59, l60, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l61 = 1i32;
                    l62 = l37;
                    l63 = l58;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l62, l63, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store8(vm, 0, l65, 0u32, l61)?;
                    ops::i32_store(vm, 0, l65, 4u32, l64)?;
                    s_i32_0 = l65;
                } else {
                    l66 = 0i32;
                    l67 = 0i64;
                    l68 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i64_store(vm, 0, l69, 0u32, l67)?;
                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l66)?;
                    ops::i32_store(vm, 0, l71, 4u32, l70)?;
                    s_i32_0 = l71;
                }
            }
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                    l73 = s_i32_0;
                    s_i32_0 = l73;
                } else {
                    break 'blk_7;
                }
            }
            l74 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
            l75 = s_i64_0;
            l76 = 0i64;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    l77 = l76;
                    l78 = l75;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l77, l78, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_11;
                    }
                    l79 = l1;
                    l80 = l76;
                    l81 = l80;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l79, host)?;
                    l82 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l81, l82, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l83 = 1i32;
                            l84 = l79;
                            l85 = l80;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l84, l85, host)?;
                            l86 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store8(vm, 0, l87, 0u32, l83)?;
                            ops::i32_store(vm, 0, l87, 4u32, l86)?;
                            s_i32_0 = l87;
                        } else {
                            l88 = 0i32;
                            l89 = 0i64;
                            l90 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l91 = s_i32_0;
                            ops::i64_store(vm, 0, l91, 0u32, l89)?;
                            ops::i64_store(vm, 0, l91, 8u32, l90)?;
                            l92 = l91;
                            l93 = 0i64;
                            l94 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l95 = s_i32_0;
                            ops::i64_store(vm, 0, l95, 0u32, l93)?;
                            ops::i64_store(vm, 0, l95, 8u32, l94)?;
                            l96 = l95;
                            l97 = 0i64;
                            l98 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l99 = s_i32_0;
                            ops::i64_store(vm, 0, l99, 0u32, l97)?;
                            ops::i64_store(vm, 0, l99, 8u32, l98)?;
                            l100 = l99;
                            l101 = 0i64;
                            l102 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l103 = s_i32_0;
                            ops::i64_store(vm, 0, l103, 0u32, l101)?;
                            ops::i64_store(vm, 0, l103, 8u32, l102)?;
                            l104 = l103;
                            l105 = 0i32;
                            l106 = 0i32;
                            l107 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, l92)?;
                            ops::i32_store(vm, 0, l110, 4u32, l96)?;
                            ops::i32_store(vm, 0, l110, 8u32, l100)?;
                            ops::i32_store(vm, 0, l110, 12u32, l104)?;
                            ops::i32_store8(vm, 0, l110, 16u32, l105)?;
                            ops::i32_store8(vm, 0, l110, 17u32, l106)?;
                            ops::i32_store8(vm, 0, l110, 18u32, l107)?;
                            ops::i32_store(vm, 0, l110, 20u32, l109)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store8(vm, 0, l112, 0u32, l88)?;
                            ops::i32_store(vm, 0, l112, 4u32, l111)?;
                            s_i32_0 = l112;
                        }
                    }
                    l113 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l113, 0u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l113, 4u32)?;
                            l114 = s_i32_0;
                            s_i32_0 = l114;
                        } else {
                            break 'blk_11;
                        }
                    }
                    l115 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l115, 8u32)?;
                    l116 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l116, host)?;
                    l117 = s_i32_0;
                    l118 = l74;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l117, l118, host)?;
                    l119 = s_i32_0;
                    'blk_15: {
                        if l119 != 0 {
                            l120 = l14;
                            l121 = l115;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l120, l121, host)?;
                            l122 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                            l123 = s_i32_0;
                            l124 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l123, l124, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l125 = l14;
                                    l126 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l127 = s_i32_0;
                                    ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                                    ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                                    l128 = l127;
                                    s_i32_0 = ops::i32_load(vm, 0, l122, 12u32)?;
                                    l129 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l130 = s_i32_0;
                                    ops::i32_store(vm, 0, l130, 0u32, l125)?;
                                    ops::i32_store8(vm, 0, l130, 4u32, l126)?;
                                    ops::i32_store(vm, 0, l130, 8u32, l128)?;
                                    ops::i32_store(vm, 0, l130, 12u32, l129)?;
                                    l131 = l130;
                                    return Ok(l131);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l122, 4u32)?;
                            l132 = s_i32_0;
                            l133 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l132, l133, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    l134 = l76;
                                    l135 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 19usize, l134, l135, host)?;
                                    l76 = s_i64_0;
                                    continue 'blk_12;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l122, 8u32)?;
                            vm.deduct_1(host)?;
                            l136 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l36, host)?;
                            l137 = s_i64_0;
                            l138 = l36;
                            l139 = l136;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l138, l139, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, l136, 12u32)?;
                            l140 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l140, host)?;
                            l141 = s_i32_0;
                            l142 = l35;
                            l143 = l141;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l142, l143, host)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
                                    l144 = s_i32_0;
                                    l145 = l144;
                                    l146 = l136;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l145, l146, host)?;
                                    l147 = l55;
                                    'blk_19: {
                                        'blk_20: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(1i32) != 0 {
                                                break 'blk_19;
                                            }
                                            l148 = l147;
                                            l149 = l148;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l39, host)?;
                                            l150 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l149, l150, host)?;
                                            'blk_21: {
                                                if s_i32_0 != 0 {
                                                    l151 = 1i32;
                                                    l152 = l39;
                                                    l153 = l148;
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 21usize, l152, l153, host)?;
                                                    l154 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l155 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l155, 0u32, l151)?;
                                                    ops::i64_store(vm, 0, l155, 8u32, l154)?;
                                                    s_i32_0 = l155;
                                                } else {
                                                    l156 = 0i32;
                                                    l157 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l158 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l158, 0u32, l156)?;
                                                    ops::i64_store(vm, 0, l158, 8u32, l157)?;
                                                    s_i32_0 = l158;
                                                }
                                            }
                                            l159 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l159, 0u32)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l159, 8u32)?;
                                                    l160 = s_i64_0;
                                                    s_i64_0 = l160;
                                                } else {
                                                    break 'blk_19;
                                                }
                                            }
                                            l161 = s_i64_0;
                                            l162 = l161;
                                            l163 = -1i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l162, l163, host)?;
                                            'blk_23: {
                                                if s_i32_0 != 0 {
                                                    break 'blk_19;
                                                } else {
                                                }
                                            }
                                            l164 = l161;
                                            l165 = l164;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l36, host)?;
                                            l166 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l165, l166, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    l167 = 1i32;
                                                    l168 = l36;
                                                    l169 = l164;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l168, l169, host)?;
                                                    l170 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l171 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l171, 0u32, l167)?;
                                                    ops::i32_store(vm, 0, l171, 4u32, l170)?;
                                                    s_i32_0 = l171;
                                                } else {
                                                    l172 = 0i32;
                                                    l173 = 0i64;
                                                    l174 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l175 = s_i32_0;
                                                    ops::i64_store(vm, 0, l175, 0u32, l173)?;
                                                    ops::i64_store(vm, 0, l175, 8u32, l174)?;
                                                    l176 = l175;
                                                    l177 = 0i64;
                                                    l178 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l179 = s_i32_0;
                                                    ops::i64_store(vm, 0, l179, 0u32, l177)?;
                                                    ops::i64_store(vm, 0, l179, 8u32, l178)?;
                                                    l180 = l179;
                                                    l181 = 0i64;
                                                    l182 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l183 = s_i32_0;
                                                    ops::i64_store(vm, 0, l183, 0u32, l181)?;
                                                    ops::i64_store(vm, 0, l183, 8u32, l182)?;
                                                    l184 = l183;
                                                    l185 = 0i64;
                                                    l186 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l187 = s_i32_0;
                                                    ops::i64_store(vm, 0, l187, 0u32, l185)?;
                                                    ops::i64_store(vm, 0, l187, 8u32, l186)?;
                                                    l188 = l187;
                                                    l189 = 0i32;
                                                    l190 = 0i32;
                                                    l191 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l192 = s_i32_0;
                                                    ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                                                    ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                                                    l193 = l192;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                    l194 = s_i32_0;
                                                    ops::i32_store(vm, 0, l194, 0u32, l176)?;
                                                    ops::i32_store(vm, 0, l194, 4u32, l180)?;
                                                    ops::i32_store(vm, 0, l194, 8u32, l184)?;
                                                    ops::i32_store(vm, 0, l194, 12u32, l188)?;
                                                    ops::i32_store8(vm, 0, l194, 16u32, l189)?;
                                                    ops::i32_store8(vm, 0, l194, 17u32, l190)?;
                                                    ops::i32_store8(vm, 0, l194, 18u32, l191)?;
                                                    ops::i32_store(vm, 0, l194, 20u32, l193)?;
                                                    l195 = l194;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l196 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l196, 0u32, l172)?;
                                                    ops::i32_store(vm, 0, l196, 4u32, l195)?;
                                                    s_i32_0 = l196;
                                                }
                                            }
                                            l197 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l197, 0u32)?;
                                            'blk_25: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l197, 4u32)?;
                                                    l198 = s_i32_0;
                                                    l199 = l144;
                                                    l200 = l198;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l199, l200, host)?;
                                                } else {
                                                    break 'blk_19;
                                                }
                                            }
                                            l201 = l147;
                                            l202 = l201;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 11usize, l38, host)?;
                                            l203 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l202, l203, host)?;
                                            'blk_26: {
                                                if s_i32_0 != 0 {
                                                    l204 = 1i32;
                                                    l205 = l38;
                                                    l206 = l201;
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 21usize, l205, l206, host)?;
                                                    l207 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l208 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l208, 0u32, l204)?;
                                                    ops::i64_store(vm, 0, l208, 8u32, l207)?;
                                                    s_i32_0 = l208;
                                                } else {
                                                    l209 = 0i32;
                                                    l210 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l211 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l211, 0u32, l209)?;
                                                    ops::i64_store(vm, 0, l211, 8u32, l210)?;
                                                    s_i32_0 = l211;
                                                }
                                            }
                                            l212 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l212, 0u32)?;
                                            'blk_27: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = ops::i64_load(vm, 0, l212, 8u32)?;
                                                    l213 = s_i64_0;
                                                    s_i64_0 = l213;
                                                } else {
                                                    break 'blk_19;
                                                }
                                            }
                                            l147 = s_i64_0;
                                            continue 'blk_20;
                                            break 'blk_20;
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l144, host)?;
                                    l214 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l214, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
                                    l215 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l214, host)?;
                                    l216 = s_i64_0;
                                    'blk_28: {
                                        'blk_29: loop {
                                            vm.deduct_1(host)?;
                                            l217 = l216;
                                            l218 = 0i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 23usize, l217, l218, host)?;
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_28;
                                            }
                                            l219 = l216;
                                            l220 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 24usize, l219, l220, host)?;
                                            l216 = s_i64_0;
                                            l221 = l214;
                                            l222 = l216;
                                            l223 = l222;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l221, host)?;
                                            l224 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l223, l224, host)?;
                                            'blk_30: {
                                                if s_i32_0 != 0 {
                                                    l225 = 1i32;
                                                    l226 = l221;
                                                    l227 = l222;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l226, l227, host)?;
                                                    l228 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l229 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l229, 0u32, l225)?;
                                                    ops::i32_store(vm, 0, l229, 4u32, l228)?;
                                                    s_i32_0 = l229;
                                                } else {
                                                    l230 = 0i32;
                                                    l231 = 0i64;
                                                    l232 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l233 = s_i32_0;
                                                    ops::i64_store(vm, 0, l233, 0u32, l231)?;
                                                    ops::i64_store(vm, 0, l233, 8u32, l232)?;
                                                    l234 = l233;
                                                    l235 = 0i64;
                                                    l236 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l237 = s_i32_0;
                                                    ops::i64_store(vm, 0, l237, 0u32, l235)?;
                                                    ops::i64_store(vm, 0, l237, 8u32, l236)?;
                                                    l238 = l237;
                                                    l239 = 0i64;
                                                    l240 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l241 = s_i32_0;
                                                    ops::i64_store(vm, 0, l241, 0u32, l239)?;
                                                    ops::i64_store(vm, 0, l241, 8u32, l240)?;
                                                    l242 = l241;
                                                    l243 = 0i64;
                                                    l244 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l245 = s_i32_0;
                                                    ops::i64_store(vm, 0, l245, 0u32, l243)?;
                                                    ops::i64_store(vm, 0, l245, 8u32, l244)?;
                                                    l246 = l245;
                                                    l247 = 0i32;
                                                    l248 = 0i32;
                                                    l249 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l250 = s_i32_0;
                                                    ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
                                                    ops::i32_store(vm, 0, l250, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l250, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
                                                    l251 = l250;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                    l252 = s_i32_0;
                                                    ops::i32_store(vm, 0, l252, 0u32, l234)?;
                                                    ops::i32_store(vm, 0, l252, 4u32, l238)?;
                                                    ops::i32_store(vm, 0, l252, 8u32, l242)?;
                                                    ops::i32_store(vm, 0, l252, 12u32, l246)?;
                                                    ops::i32_store8(vm, 0, l252, 16u32, l247)?;
                                                    ops::i32_store8(vm, 0, l252, 17u32, l248)?;
                                                    ops::i32_store8(vm, 0, l252, 18u32, l249)?;
                                                    ops::i32_store(vm, 0, l252, 20u32, l251)?;
                                                    l253 = l252;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l254 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l254, 0u32, l230)?;
                                                    ops::i32_store(vm, 0, l254, 4u32, l253)?;
                                                    s_i32_0 = l254;
                                                }
                                            }
                                            l255 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l255, 0u32)?;
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l255, 4u32)?;
                                                    l256 = s_i32_0;
                                                    l257 = l215;
                                                    l258 = l256;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l257, l258, host)?;
                                                } else {
                                                }
                                            }
                                            continue 'blk_29;
                                            break 'blk_29;
                                        }
                                    }
                                    l259 = l14;
                                    l260 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l215, host)?;
                                    l261 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l262 = s_i32_0;
                                    ops::i32_store(vm, 0, l262, 0u32, ops::i32_add(l262, 16i32))?;
                                    ops::i32_store(vm, 0, l262, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l262, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l262, 12u32, 1i32)?;
                                    l263 = l262;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l264 = s_i32_0;
                                    ops::i32_store(vm, 0, l264, 0u32, l259)?;
                                    ops::i32_store8(vm, 0, l264, 4u32, l260)?;
                                    ops::i32_store(vm, 0, l264, 8u32, l261)?;
                                    ops::i32_store(vm, 0, l264, 12u32, l263)?;
                                    l265 = l264;
                                    return Ok(l265);
                                } else {
                                }
                            }
                            l266 = l14;
                            s_i32_0 = ops::i32_load(vm, 0, l136, 12u32)?;
                            l267 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l266, l267, host)?;
                            l268 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l268, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l268, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l269 = l14;
                                    l270 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l271 = s_i32_0;
                                    ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                                    ops::i32_store(vm, 0, l271, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l271, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                                    l272 = l271;
                                    s_i32_0 = ops::i32_load(vm, 0, l268, 12u32)?;
                                    l273 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l274 = s_i32_0;
                                    ops::i32_store(vm, 0, l274, 0u32, l269)?;
                                    ops::i32_store8(vm, 0, l274, 4u32, l270)?;
                                    ops::i32_store(vm, 0, l274, 8u32, l272)?;
                                    ops::i32_store(vm, 0, l274, 12u32, l273)?;
                                    l275 = l274;
                                    return Ok(l275);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l268, 8u32)?;
                            l276 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l276, 0u32)?;
                            l277 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l276, 4u32)?;
                            l278 = s_i32_0;
                            l279 = 0i32;
                            'blk_33: {
                                'blk_34: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l279, l278) != 0 {
                                        break 'blk_33;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l277, ops::i32_mul(l279, 4i32)), 0u32)?;
                                    l280 = s_i32_0;
                                    'blk_35: {
                                        l281 = l40;
                                        l282 = l280;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l281, l282, host)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                        'blk_36: {
                                            if s_i32_0 != 0 {
                                                l283 = l40;
                                                l284 = l280;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l283, l284, host)?;
                                                l40 = s_i32_0;
                                                l285 = l37;
                                                l286 = l280;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l285, l286, host)?;
                                                l287 = l38;
                                                l288 = l55;
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l287, l288, host)?;
                                                l289 = l39;
                                                l290 = l137;
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l289, l290, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l279 = ops::i32_add(l279, 1i32);
                                    continue 'blk_34;
                                    break 'blk_34;
                                }
                            }
                        } else {
                        }
                    }
                    l291 = l76;
                    l292 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 19usize, l291, l292, host)?;
                    l76 = s_i64_0;
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            l293 = l55;
            l294 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 19usize, l293, l294, host)?;
            l55 = s_i64_0;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l295 = l14;
    l296 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l297 = s_i32_0;
    ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
    l298 = l297;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l299 = s_i32_0;
    ops::i32_store(vm, 0, l299, 0u32, ops::i32_add(l299, 16i32))?;
    ops::i32_store(vm, 0, l299, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l299, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l299, 12u32, 1i32)?;
    l300 = l299;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l301 = s_i32_0;
    ops::i32_store(vm, 0, l301, 0u32, l295)?;
    ops::i32_store8(vm, 0, l301, 4u32, l296)?;
    ops::i32_store(vm, 0, l301, 8u32, l298)?;
    ops::i32_store(vm, 0, l301, 12u32, l300)?;
    l302 = l301;
    return Ok(l302);
    }

}
