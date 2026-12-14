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

//! Generated native Rust WebAssembly substitute chunk `85900_46192_6`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_2ce10a334fcb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 58i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            l10 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l9)?;
            ops::i32_store8(vm, 0, l16, 1u32, l10)?;
            ops::i32_store(vm, 0, l16, 4u32, l12)?;
            ops::i32_store(vm, 0, l16, 8u32, l13)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l17);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    l18 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l3, 0i64, l18, host)?;
    l19 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l18, 1i64, host)?;
    s_i32_2 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l3, s_i64_1, ops::i64_extend_i32_u(s_i32_2), host)?;
    l20 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l21 = s_i32_1;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l21, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l21, 17u32, 99i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l21, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            'blk_3: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l22 = 1i32;
                    l23 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    l25 = l24;
                    l26 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 55i32, host)?;
                    l28 = s_i32_1;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 39i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 39i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l28, 16u32, 7152877814187846981i64)?;
                    ops::i64_store(vm, 0, l28, 24u32, 7018988054101127968i64)?;
                    ops::i64_store(vm, 0, l28, 32u32, 7216772586466731118i64)?;
                    ops::i64_store(vm, 0, l28, 40u32, 7310584008245983843i64)?;
                    ops::i32_store8(vm, 0, l28, 48u32, 114i32)?;
                    ops::i32_store8(vm, 0, l28, 49u32, 97i32)?;
                    ops::i32_store8(vm, 0, l28, 50u32, 108i32)?;
                    ops::i32_store8(vm, 0, l28, 51u32, 32i32)?;
                    ops::i32_store8(vm, 0, l28, 52u32, 97i32)?;
                    ops::i32_store8(vm, 0, l28, 53u32, 116i32)?;
                    ops::i32_store8(vm, 0, l28, 54u32, 32i32)?;
                    l29 = l28;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l30 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l31 = s_i32_1;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l31, 16u32, l29)?;
                    ops::i32_store(vm, 0, l31, 20u32, l30)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l27, l31, host)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    vm.deduct_1(host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l22)?;
                    ops::i32_store8(vm, 0, l33, 1u32, l23)?;
                    ops::i32_store(vm, 0, l33, 4u32, l25)?;
                    ops::i32_store(vm, 0, l33, 8u32, l26)?;
                    ops::i32_store(vm, 0, l33, 12u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l36 = 1i32;
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    l40 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l36)?;
                    ops::i32_store8(vm, 0, l42, 1u32, l37)?;
                    ops::i32_store(vm, 0, l42, 4u32, l39)?;
                    ops::i32_store(vm, 0, l42, 8u32, l40)?;
                    ops::i32_store(vm, 0, l42, 12u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l43);
                } else {
                }
            }
            l44 = 1i32;
            l45 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = ops::i32_load(vm, 0, l35, 4u32)?;
            l46 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l47 = s_i32_1;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 16u32, l46)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l47, host)?;
            l48 = s_i32_0;
            l49 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l44)?;
            ops::i32_store8(vm, 0, l52, 1u32, l45)?;
            ops::i32_store(vm, 0, l52, 4u32, l48)?;
            ops::i32_store(vm, 0, l52, 8u32, l49)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l52, 12u32, l51)?;
            l53 = l52;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l53);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l54 = s_i32_1;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l54, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l54, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l54, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l54, 19u32, 111i32)?;
    ops::i32_store8(vm, 0, l54, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l54, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l20, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l55 = 1i32;
                    l56 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    l59 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l61 = s_i32_1;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l61, 16u32, 2336936577129475669i64)?;
                    ops::i64_store(vm, 0, l61, 24u32, 7286914792565077075i64)?;
                    ops::i64_store(vm, 0, l61, 32u32, 7449362941355192946i64)?;
                    ops::i32_store8(vm, 0, l61, 40u32, 32i32)?;
                    ops::i32_store8(vm, 0, l61, 41u32, 39i32)?;
                    l62 = l61;
                    l63 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l64 = s_i32_1;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 5i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l64, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l64, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l64, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l64, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l64, 20u32, 32i32)?;
                    l65 = l64;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l66 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l67 = s_i32_1;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l67, 16u32, l62)?;
                    ops::i32_store(vm, 0, l67, 20u32, l63)?;
                    ops::i32_store(vm, 0, l67, 24u32, l65)?;
                    ops::i32_store(vm, 0, l67, 28u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l60, l67, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store8(vm, 0, l69, 0u32, l55)?;
                    ops::i32_store8(vm, 0, l69, 1u32, l56)?;
                    ops::i32_store(vm, 0, l69, 4u32, l58)?;
                    ops::i32_store(vm, 0, l69, 8u32, l59)?;
                    ops::i32_store(vm, 0, l69, 12u32, l68)?;
                    l70 = l69;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l70);
                } else {
                }
            }
            l71 = 1i32;
            l72 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l74, 16u32, l73)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l20, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l74, s_i32_1, host)?;
            l75 = s_i32_0;
            l76 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store8(vm, 0, l79, 0u32, l71)?;
            ops::i32_store8(vm, 0, l79, 1u32, l72)?;
            ops::i32_store(vm, 0, l79, 4u32, l75)?;
            ops::i32_store(vm, 0, l79, 8u32, l76)?;
            ops::i32_store(vm, 0, l79, 12u32, l78)?;
            l80 = l79;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l80);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
    'blk_7: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l81 = s_i32_1;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l81, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l81, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l81, 17u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l81, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                    l82 = s_i32_1;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l82, 16u32, 105i32)?;
                    ops::i32_store8(vm, 0, l82, 17u32, 51i32)?;
                    ops::i32_store8(vm, 0, l82, 18u32, 50i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l82, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                            l83 = s_i32_1;
                            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                            ops::i32_store(vm, 0, l83, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l83, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l83, 16u32, 117i32)?;
                            ops::i32_store8(vm, 0, l83, 17u32, 51i32)?;
                            ops::i32_store8(vm, 0, l83, 18u32, 50i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l83, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                                    l84 = s_i32_1;
                                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                                    ops::i32_store(vm, 0, l84, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l84, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l84, 16u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l84, 17u32, 54i32)?;
                                    ops::i32_store8(vm, 0, l84, 18u32, 52i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l84, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                                            l85 = s_i32_1;
                                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                                            ops::i32_store(vm, 0, l85, 4u32, 3i32)?;
                                            ops::i32_store(vm, 0, l85, 8u32, 3i32)?;
                                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l85, 16u32, 117i32)?;
                                            ops::i32_store8(vm, 0, l85, 17u32, 54i32)?;
                                            ops::i32_store8(vm, 0, l85, 18u32, 52i32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l85, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                    l86 = s_i32_1;
                                                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                                                    ops::i32_store(vm, 0, l86, 4u32, 4i32)?;
                                                    ops::i32_store(vm, 0, l86, 8u32, 4i32)?;
                                                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                                                    ops::i32_store8(vm, 0, l86, 16u32, 105i32)?;
                                                    ops::i32_store8(vm, 0, l86, 17u32, 49i32)?;
                                                    ops::i32_store8(vm, 0, l86, 18u32, 50i32)?;
                                                    ops::i32_store8(vm, 0, l86, 19u32, 56i32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l86, host)?;
                                                    'blk_13: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                            l87 = s_i32_1;
                                                            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                                            ops::i32_store(vm, 0, l87, 4u32, 4i32)?;
                                                            ops::i32_store(vm, 0, l87, 8u32, 4i32)?;
                                                            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                                            ops::i32_store8(vm, 0, l87, 16u32, 117i32)?;
                                                            ops::i32_store8(vm, 0, l87, 17u32, 49i32)?;
                                                            ops::i32_store8(vm, 0, l87, 18u32, 50i32)?;
                                                            ops::i32_store8(vm, 0, l87, 19u32, 56i32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l87, host)?;
                                                            'blk_14: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                                                                    l88 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                                                                    ops::i32_store(vm, 0, l88, 4u32, 3i32)?;
                                                                    ops::i32_store(vm, 0, l88, 8u32, 3i32)?;
                                                                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                                                                    ops::i32_store8(vm, 0, l88, 16u32, 105i32)?;
                                                                    ops::i32_store8(vm, 0, l88, 17u32, 110i32)?;
                                                                    ops::i32_store8(vm, 0, l88, 18u32, 116i32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l88, host)?;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            l89 = 0i32;
            l90 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l91 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            l92 = l91;
            l93 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l89)?;
            ops::i32_store8(vm, 0, l96, 1u32, l90)?;
            ops::i32_store(vm, 0, l96, 4u32, l92)?;
            ops::i32_store(vm, 0, l96, 8u32, l93)?;
            ops::i32_store(vm, 0, l96, 12u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l97);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l3, 1i32, host)?;
    l98 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l98, 0u32)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l99 = 0i32;
            vm.deduct_1(host)?;
            l100 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            l102 = l101;
            l103 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            l105 = l104;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store8(vm, 0, l106, 0u32, l99)?;
            ops::i32_store8(vm, 0, l106, 1u32, l100)?;
            ops::i32_store(vm, 0, l106, 4u32, l102)?;
            ops::i32_store(vm, 0, l106, 8u32, l103)?;
            ops::i32_store(vm, 0, l106, 12u32, l105)?;
            l107 = l106;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l107);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l108 = s_i32_1;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l108, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l108, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l108, 17u32, 112i32)?;
    ops::i32_store8(vm, 0, l108, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l108, 19u32, 105i32)?;
    ops::i32_store8(vm, 0, l108, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l108, 21u32, 110i32)?;
    ops::i32_store8(vm, 0, l108, 22u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l19, l108, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l109 = s_i32_1;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l109, 16u32, 114i32)?;
            ops::i32_store8(vm, 0, l109, 17u32, 101i32)?;
            ops::i32_store8(vm, 0, l109, 18u32, 115i32)?;
            ops::i32_store8(vm, 0, l109, 19u32, 117i32)?;
            ops::i32_store8(vm, 0, l109, 20u32, 108i32)?;
            ops::i32_store8(vm, 0, l109, 21u32, 116i32)?;
            ops::i32_store8(vm, 0, l109, 22u32, 47i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l19, l109, host)?;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l110 = s_i32_0;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l110, 16u32, 47i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l110, l19, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 16usize, s_i32_0, s_i32_1, l4, l5, host)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l112 = 1i32;
                    l113 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                    ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                    l115 = l114;
                    l116 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l111, 8u32)?;
                    l117 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store8(vm, 0, l118, 0u32, l112)?;
                    ops::i32_store8(vm, 0, l118, 1u32, l113)?;
                    ops::i32_store(vm, 0, l118, 4u32, l115)?;
                    ops::i32_store(vm, 0, l118, 8u32, l116)?;
                    ops::i32_store(vm, 0, l118, 12u32, l117)?;
                    l119 = l118;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l119);
                } else {
                }
            }
            s_i32_3 = ops::i32_load(vm, 0, l111, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, l1, l2, s_i32_3, l20, l4, l5, l6, host)?;
            l120 = s_i32_0;
            l121 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l120, 0u32)?;
            l122 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
            l123 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l120, 8u32)?;
            l124 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l120, 12u32)?;
            l125 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l126 = s_i32_0;
            ops::i32_store8(vm, 0, l126, 0u32, l121)?;
            ops::i32_store8(vm, 0, l126, 1u32, l122)?;
            ops::i32_store(vm, 0, l126, 4u32, l123)?;
            ops::i32_store(vm, 0, l126, 8u32, l124)?;
            ops::i32_store(vm, 0, l126, 12u32, l125)?;
            l127 = l126;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l127);
        } else {
        }
    }
    l128 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l129 = l130;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l131 = s_i32_1;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l131, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l131, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l131, 18u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l19, l131, host)?;
    l132 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l132, 0u32)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
            l133 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l133, 47i32, host)?;
            l134 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l134, 0u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l133, host)?;
                    l135 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l136 = 1i32;
                            l137 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l138 = s_i32_0;
                            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                            l139 = l138;
                            l140 = l1;
                            s_i32_0 = ops::i32_load(vm, 0, l135, 8u32)?;
                            l141 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l142 = s_i32_0;
                            ops::i32_store8(vm, 0, l142, 0u32, l136)?;
                            ops::i32_store8(vm, 0, l142, 1u32, l137)?;
                            ops::i32_store(vm, 0, l142, 4u32, l139)?;
                            ops::i32_store(vm, 0, l142, 8u32, l140)?;
                            ops::i32_store(vm, 0, l142, 12u32, l141)?;
                            l143 = l142;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l143);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, s_i32_0, host)?;
                    l129 = s_i32_0;
                } else {
                    l144 = 1i32;
                    l145 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l146 = s_i32_0;
                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                    ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                    l147 = l146;
                    l148 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l149 = s_i32_0;
                    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                    ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l150 = s_i32_1;
                    ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                    ops::i32_store(vm, 0, l150, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l150, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l150, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l150, 24u32, 7957688057513471589i64)?;
                    ops::i64_store(vm, 0, l150, 32u32, 8245937413259687027i64)?;
                    ops::i32_store8(vm, 0, l150, 40u32, 32i32)?;
                    ops::i32_store8(vm, 0, l150, 41u32, 39i32)?;
                    l151 = l150;
                    l152 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l153 = s_i32_1;
                    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                    ops::i32_store(vm, 0, l153, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l153, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l153, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l153, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l153, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l153, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l153, 20u32, 32i32)?;
                    l154 = l153;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l155 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l156 = s_i32_1;
                    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                    ops::i32_store(vm, 0, l156, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l156, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l156, 16u32, l151)?;
                    ops::i32_store(vm, 0, l156, 20u32, l152)?;
                    ops::i32_store(vm, 0, l156, 24u32, l154)?;
                    ops::i32_store(vm, 0, l156, 28u32, l155)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l149, l156, host)?;
                    l157 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l158 = s_i32_0;
                    ops::i32_store8(vm, 0, l158, 0u32, l144)?;
                    ops::i32_store8(vm, 0, l158, 1u32, l145)?;
                    ops::i32_store(vm, 0, l158, 4u32, l147)?;
                    ops::i32_store(vm, 0, l158, 8u32, l148)?;
                    ops::i32_store(vm, 0, l158, 12u32, l157)?;
                    l159 = l158;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l159);
                }
            }
        } else {
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
            l160 = s_i32_3;
            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
            ops::i32_store(vm, 0, l160, 4u32, 21i32)?;
            ops::i32_store(vm, 0, l160, 8u32, 21i32)?;
            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l160, 16u32, 7957688057513471589i64)?;
            ops::i64_store(vm, 0, l160, 24u32, 8245937413259687027i64)?;
            ops::i32_store8(vm, 0, l160, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l160, 33u32, 116i32)?;
            ops::i32_store8(vm, 0, l160, 34u32, 121i32)?;
            ops::i32_store8(vm, 0, l160, 35u32, 112i32)?;
            ops::i32_store8(vm, 0, l160, 36u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 20usize, l19, l4, l5, l160, host)?;
            l161 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l161, 4u32)?;
            'blk_23: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l162 = 1i32;
                    l163 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l164 = s_i32_0;
                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                    l165 = l164;
                    l166 = l1;
                    l167 = l161;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l168 = s_i32_0;
                    ops::i32_store8(vm, 0, l168, 0u32, l162)?;
                    ops::i32_store8(vm, 0, l168, 1u32, l163)?;
                    ops::i32_store(vm, 0, l168, 4u32, l165)?;
                    ops::i32_store(vm, 0, l168, 8u32, l166)?;
                    ops::i32_store(vm, 0, l168, 12u32, l167)?;
                    l169 = l168;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l169);
                } else {
                }
            }
            l128 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l19, host)?;
            l129 = s_i32_0;
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l170 = s_i32_3;
    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
    ops::i32_store(vm, 0, l170, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l170, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l170, 16u32, 8241998674712161893i64)?;
    ops::i32_store8(vm, 0, l170, 24u32, 105i32)?;
    ops::i32_store8(vm, 0, l170, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l170, 26u32, 110i32)?;
    ops::i32_store8(vm, 0, l170, 27u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 20usize, l20, l4, l5, l170, host)?;
    l171 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l171, 4u32)?;
    'blk_24: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l172 = 1i32;
            l173 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l174 = s_i32_0;
            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
            l175 = l174;
            l176 = l1;
            l177 = l171;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l178 = s_i32_0;
            ops::i32_store8(vm, 0, l178, 0u32, l172)?;
            ops::i32_store8(vm, 0, l178, 1u32, l173)?;
            ops::i32_store(vm, 0, l178, 4u32, l175)?;
            ops::i32_store(vm, 0, l178, 8u32, l176)?;
            ops::i32_store(vm, 0, l178, 12u32, l177)?;
            l179 = l178;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l179);
        } else {
        }
    }
    l180 = 0i32;
    l181 = 0i32;
    'blk_25: {
        if l128 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 36u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 40u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, s_i32_1, l19, l20, host)?;
            l182 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l182, 0u32)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l182, 1u32)?;
                    'blk_27: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l183 = 1i32;
                            l184 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l185 = s_i32_0;
                            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
                            ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
                            l186 = l185;
                            l187 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l188 = s_i32_0;
                            ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                            ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
                            l189 = s_i32_1;
                            ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
                            ops::i32_store(vm, 0, l189, 4u32, 22i32)?;
                            ops::i32_store(vm, 0, l189, 8u32, 22i32)?;
                            ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l189, 16u32, 2336936577129475669i64)?;
                            ops::i64_store(vm, 0, l189, 24u32, 8241998674712161893i64)?;
                            ops::i32_store8(vm, 0, l189, 32u32, 105i32)?;
                            ops::i32_store8(vm, 0, l189, 33u32, 97i32)?;
                            ops::i32_store8(vm, 0, l189, 34u32, 110i32)?;
                            ops::i32_store8(vm, 0, l189, 35u32, 116i32)?;
                            ops::i32_store8(vm, 0, l189, 36u32, 32i32)?;
                            ops::i32_store8(vm, 0, l189, 37u32, 39i32)?;
                            l190 = l189;
                            l191 = l3;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                            l192 = s_i32_1;
                            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                            ops::i32_store(vm, 0, l192, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l192, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l192, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l192, 17u32, 32i32)?;
                            ops::i32_store8(vm, 0, l192, 18u32, 97i32)?;
                            ops::i32_store8(vm, 0, l192, 19u32, 116i32)?;
                            ops::i32_store8(vm, 0, l192, 20u32, 32i32)?;
                            l193 = l192;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                            l194 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                            l195 = s_i32_1;
                            ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
                            ops::i32_store(vm, 0, l195, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l195, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l195, 16u32, l190)?;
                            ops::i32_store(vm, 0, l195, 20u32, l191)?;
                            ops::i32_store(vm, 0, l195, 24u32, l193)?;
                            ops::i32_store(vm, 0, l195, 28u32, l194)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l188, l195, host)?;
                            l196 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l197 = s_i32_0;
                            ops::i32_store8(vm, 0, l197, 0u32, l183)?;
                            ops::i32_store8(vm, 0, l197, 1u32, l184)?;
                            ops::i32_store(vm, 0, l197, 4u32, l186)?;
                            ops::i32_store(vm, 0, l197, 8u32, l187)?;
                            ops::i32_store(vm, 0, l197, 12u32, l196)?;
                            l198 = l197;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l198);
                        } else {
                        }
                    }
                    l180 = 1i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l182, 2u32)?;
                    l181 = s_i32_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 22usize, l0, l1, l2, l4, l6, host)?;
    l199 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l199, 0u32)?;
    'blk_28: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l200 = 1i32;
            l201 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l202 = s_i32_0;
            ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
            ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
            l203 = l202;
            s_i32_0 = ops::i32_load(vm, 0, l199, 8u32)?;
            l204 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l199, 12u32)?;
            l205 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l206 = s_i32_0;
            ops::i32_store8(vm, 0, l206, 0u32, l200)?;
            ops::i32_store8(vm, 0, l206, 1u32, l201)?;
            ops::i32_store(vm, 0, l206, 4u32, l203)?;
            ops::i32_store(vm, 0, l206, 8u32, l204)?;
            ops::i32_store(vm, 0, l206, 12u32, l205)?;
            l207 = l206;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l207);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l199, 4u32)?;
    l208 = s_i32_0;
    'blk_29: {
        if l180 != 0 {
            'blk_30: {
                if l181 != 0 {
                    s_i64_0 = 1i64;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l209 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l210 = s_i32_0;
            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
            ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
            l211 = s_i32_1;
            ops::i32_store(vm, 0, l211, 0u32, ops::i32_add(l211, 16i32))?;
            ops::i32_store(vm, 0, l211, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l211, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l211, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l211, 16u32, 7957688057513471557i64)?;
            ops::i64_store(vm, 0, l211, 24u32, 8245937413259687027i64)?;
            ops::i32_store8(vm, 0, l211, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l211, 33u32, 39i32)?;
            l212 = l211;
            l213 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l214 = s_i32_1;
            ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
            ops::i32_store(vm, 0, l214, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l214, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l214, 16u32, 39i32)?;
            l215 = l214;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l216 = s_i32_1;
            ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
            ops::i32_store(vm, 0, l216, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l216, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l216, 16u32, l212)?;
            ops::i32_store(vm, 0, l216, 20u32, l213)?;
            ops::i32_store(vm, 0, l216, 24u32, l215)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l210, l216, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l208, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 23usize, s_i32_0, l4, l5, l209, ops::i64_extend_i32_u(s_i32_4), host)?;
            l217 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l217, 4u32)?;
            'blk_31: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l218 = 1i32;
                    l219 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l220 = s_i32_0;
                    ops::i32_store(vm, 0, l220, 0u32, ops::i32_add(l220, 16i32))?;
                    ops::i32_store(vm, 0, l220, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l220, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l220, 12u32, 1i32)?;
                    l221 = l220;
                    s_i32_0 = ops::i32_load(vm, 0, l199, 8u32)?;
                    l222 = s_i32_0;
                    l223 = l217;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l224 = s_i32_0;
                    ops::i32_store8(vm, 0, l224, 0u32, l218)?;
                    ops::i32_store8(vm, 0, l224, 1u32, l219)?;
                    ops::i32_store(vm, 0, l224, 4u32, l221)?;
                    ops::i32_store(vm, 0, l224, 8u32, l222)?;
                    ops::i32_store(vm, 0, l224, 12u32, l223)?;
                    l225 = l224;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l225);
                } else {
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l208, 4u32)?;
            'blk_32: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    l226 = 1i32;
                    l227 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l228 = s_i32_0;
                    ops::i32_store(vm, 0, l228, 0u32, ops::i32_add(l228, 16i32))?;
                    ops::i32_store(vm, 0, l228, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l228, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l228, 12u32, 1i32)?;
                    l229 = l228;
                    s_i32_0 = ops::i32_load(vm, 0, l199, 8u32)?;
                    l230 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l231 = s_i32_0;
                    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l232 = s_i32_1;
                    ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
                    ops::i32_store(vm, 0, l232, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l232, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l232, 16u32, 7957688057513471557i64)?;
                    ops::i64_store(vm, 0, l232, 24u32, 8245937413259687027i64)?;
                    ops::i32_store8(vm, 0, l232, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l232, 33u32, 39i32)?;
                    l233 = l232;
                    l234 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l235 = s_i32_1;
                    ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                    ops::i32_store(vm, 0, l235, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l235, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l235, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l235, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l235, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l235, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l235, 20u32, 32i32)?;
                    l236 = l235;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l237 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 51i32, host)?;
                    l238 = s_i32_1;
                    ops::i32_store(vm, 0, l238, 0u32, ops::i32_add(l238, 16i32))?;
                    ops::i32_store(vm, 0, l238, 4u32, 35i32)?;
                    ops::i32_store(vm, 0, l238, 8u32, 35i32)?;
                    ops::i32_store(vm, 0, l238, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l238, 16u32, 8319383698989933856i64)?;
                    ops::i64_store(vm, 0, l238, 24u32, 8391173045207982368i64)?;
                    ops::i64_store(vm, 0, l238, 32u32, 8028925695094698272i64)?;
                    ops::i64_store(vm, 0, l238, 40u32, 7887324063362737249i64)?;
                    ops::i32_store8(vm, 0, l238, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l238, 49u32, 110i32)?;
                    ops::i32_store8(vm, 0, l238, 50u32, 116i32)?;
                    l239 = l238;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l240 = s_i32_1;
                    ops::i32_store(vm, 0, l240, 0u32, ops::i32_add(l240, 16i32))?;
                    ops::i32_store(vm, 0, l240, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l240, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l240, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l240, 16u32, l233)?;
                    ops::i32_store(vm, 0, l240, 20u32, l234)?;
                    ops::i32_store(vm, 0, l240, 24u32, l236)?;
                    ops::i32_store(vm, 0, l240, 28u32, l237)?;
                    ops::i32_store(vm, 0, l240, 32u32, l239)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l231, l240, host)?;
                    vm.deduct_1(host)?;
                    l241 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l242 = s_i32_0;
                    ops::i32_store8(vm, 0, l242, 0u32, l226)?;
                    ops::i32_store8(vm, 0, l242, 1u32, l227)?;
                    ops::i32_store(vm, 0, l242, 4u32, l229)?;
                    ops::i32_store(vm, 0, l242, 8u32, l230)?;
                    ops::i32_store(vm, 0, l242, 12u32, l241)?;
                    l243 = l242;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l243);
                } else {
                }
            }
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l208, 4u32)?;
    'blk_33: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l208, 0i64, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l244 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l245 = s_i32_0;
            ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
            ops::i32_store(vm, 0, l245, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l245, 8u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l245, 16u32, l244)?;
            s_i32_0 = l245;
        }
    }
    l246 = s_i32_0;
    l247 = 1i32;
    l248 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    l249 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l250 = s_i32_0;
    ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l250, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l250, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l250, 16u32, l249)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l250, l129, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l20, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l246, host)?;
    l251 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l199, 8u32)?;
    l252 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l253 = s_i32_0;
    ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
    ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
    l254 = l253;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l255 = s_i32_0;
    ops::i32_store8(vm, 0, l255, 0u32, l247)?;
    ops::i32_store8(vm, 0, l255, 1u32, l248)?;
    ops::i32_store(vm, 0, l255, 4u32, l251)?;
    ops::i32_store(vm, 0, l255, 8u32, l252)?;
    ops::i32_store(vm, 0, l255, 12u32, l254)?;
    l256 = l255;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l256);
    }

    #[inline(never)]
    pub fn f_c5bdf5b3a157(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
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
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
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
    let mut l60: i64 = 0i64;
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
    let mut l74: i64 = 0i64;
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
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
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
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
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
    let mut l139: i64 = 0i64;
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
    let mut l152: i64 = 0i64;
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
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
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
    let mut l187: i64 = 0i64;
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
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    let mut s_i64_6: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, s_i64_1, 1i64, host)?;
    s_i32_2 = ops::i32_load(vm, 0, l1, 32u32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
    l6 = s_i32_3;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l6, 16u32, 8751655595870811508i64)?;
    ops::i32_store8(vm, 0, l6, 24u32, 112i32)?;
    ops::i32_store8(vm, 0, l6, 25u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, s_i32_2, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l7, 16u32)?;
            l12 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l13 = s_i32_0;
            vm.memory_copy(0, 0, l13, l11, 44i32, host)?;
            ops::i64_store(vm, 0, l13, 0u32, l12)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l7, 24u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l8)?;
            ops::i32_store(vm, 0, l16, 4u32, l10)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    l18 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l7, 16u32)?;
    l19 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            l23 = l1;
            l24 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l25 = s_i32_0;
            vm.memory_copy(0, 0, l25, l23, 44i32, host)?;
            ops::i64_store(vm, 0, l25, 0u32, l24)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 23i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 2838795405354805024i64)?;
            ops::i32_store8(vm, 0, l28, 32u32, 44i32)?;
            ops::i32_store8(vm, 0, l28, 33u32, 32i32)?;
            ops::i32_store8(vm, 0, l28, 34u32, 39i32)?;
            ops::i32_store8(vm, 0, l28, 35u32, 47i32)?;
            ops::i32_store8(vm, 0, l28, 36u32, 100i32)?;
            ops::i32_store8(vm, 0, l28, 37u32, 99i32)?;
            ops::i32_store8(vm, 0, l28, 38u32, 47i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 55i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 39i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 39i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 7018988054101127996i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 8245844816747717742i64)?;
            ops::i64_store(vm, 0, l29, 32u32, 8462954688905437984i64)?;
            ops::i64_store(vm, 0, l29, 40u32, 7382933747339850851i64)?;
            ops::i32_store8(vm, 0, l29, 48u32, 102i32)?;
            ops::i32_store8(vm, 0, l29, 49u32, 105i32)?;
            ops::i32_store8(vm, 0, l29, 50u32, 120i32)?;
            ops::i32_store8(vm, 0, l29, 51u32, 32i32)?;
            ops::i32_store8(vm, 0, l29, 52u32, 97i32)?;
            ops::i32_store8(vm, 0, l29, 53u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 54u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l28, l29, host)?;
            l30 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l18, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l18, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l31 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l32 = s_i32_1;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l32, 16u32, l30)?;
            ops::i32_store(vm, 0, l32, 20u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l27, l32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l20)?;
            ops::i32_store(vm, 0, l34, 4u32, l22)?;
            ops::i32_store(vm, 0, l34, 8u32, l26)?;
            ops::i32_store(vm, 0, l34, 12u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l35);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l19, host)?;
    l36 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l36, 24u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l18, 24u32)?;
    'blk_3: {
        if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l36, 32u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l18, 40u32)?;
            'blk_4: {
                if ops::i64_eq(s_i64_0, s_i64_1) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            l40 = l1;
            l41 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l42 = s_i32_0;
            vm.memory_copy(0, 0, l42, l40, 44i32, host)?;
            ops::i64_store(vm, 0, l42, 0u32, l41)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l45, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l45, 24u32, 2339735894945526560i64)?;
            ops::i64_store(vm, 0, l45, 32u32, 7234303152486642785i64)?;
            ops::i32_store8(vm, 0, l45, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l45, 41u32, 119i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l46 = s_i32_2;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l46, 16u32, 8583983408548967529i64)?;
            ops::i64_store(vm, 0, l46, 24u32, 7161128523421477224i64)?;
            ops::i64_store(vm, 0, l46, 32u32, 2338042707166961765i64)?;
            ops::i64_store(vm, 0, l46, 40u32, 8751655595870811508i64)?;
            ops::i32_store8(vm, 0, l46, 48u32, 112i32)?;
            ops::i32_store8(vm, 0, l46, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l46, 50u32, 32i32)?;
            ops::i32_store8(vm, 0, l46, 51u32, 97i32)?;
            ops::i32_store8(vm, 0, l46, 52u32, 116i32)?;
            ops::i32_store8(vm, 0, l46, 53u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l45, l46, host)?;
            l47 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l18, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l18, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l48 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l49 = s_i32_1;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l49, 16u32, l47)?;
            ops::i32_store(vm, 0, l49, 20u32, l48)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l44, l49, host)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l37)?;
            ops::i32_store(vm, 0, l51, 4u32, l39)?;
            ops::i32_store(vm, 0, l51, 8u32, l43)?;
            ops::i32_store(vm, 0, l51, 12u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
    l53 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l54 = s_i32_1;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l54, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l53, l54, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l56 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    l59 = l1;
                    l60 = l19;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l61 = s_i32_0;
                    vm.memory_copy(0, 0, l61, l59, 44i32, host)?;
                    ops::i64_store(vm, 0, l61, 0u32, l60)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
                    l64 = s_i32_1;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l64, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l64, 24u32, 7791270486068978789i64)?;
                    ops::i64_store(vm, 0, l64, 32u32, 8317708033336832873i64)?;
                    ops::i64_store(vm, 0, l64, 40u32, 2338053702234239604i64)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                    l65 = s_i32_2;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l65, 16u32, 6998726215018640755i64)?;
                    ops::i64_store(vm, 0, l65, 24u32, 7957700152224216166i64)?;
                    ops::i32_store8(vm, 0, l65, 32u32, 45i32)?;
                    ops::i32_store8(vm, 0, l65, 33u32, 108i32)?;
                    ops::i32_store8(vm, 0, l65, 34u32, 105i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l66 = s_i32_3;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 7308339945077240947i64)?;
                    ops::i64_store(vm, 0, l66, 24u32, 8386019601191367712i64)?;
                    ops::i32_store8(vm, 0, l66, 32u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l65, l66, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l64, s_i32_2, host)?;
                    l67 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l36, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l36, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l68 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l69 = s_i32_1;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l69, 16u32, l67)?;
                    ops::i32_store(vm, 0, l69, 20u32, l68)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l63, l69, host)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l56)?;
                    ops::i32_store(vm, 0, l71, 4u32, l58)?;
                    ops::i32_store(vm, 0, l71, 8u32, l62)?;
                    ops::i32_store(vm, 0, l71, 12u32, l70)?;
                    l72 = l71;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l72);
                } else {
                }
            }
            l73 = l1;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l19, 1i64, host)?;
            l74 = s_i64_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l75 = s_i32_1;
            vm.memory_copy(0, 0, l75, l73, 44i32, host)?;
            ops::i64_store(vm, 0, l75, 0u32, l74)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_2;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l77 = s_i32_3;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l77, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l77, 24u32, 7596482355991768096i64)?;
            ops::i64_store(vm, 0, l77, 32u32, 8391086180584809844i64)?;
            ops::i64_store(vm, 0, l77, 40u32, 6998707544847053409i64)?;
            ops::i32_store8(vm, 0, l77, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l77, 49u32, 32i32)?;
            l78 = l77;
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l2, l3, host)?;
            l79 = s_i32_3;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l80 = s_i32_3;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l80, 16u32, l78)?;
            ops::i32_store(vm, 0, l80, 20u32, l79)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l76, l80, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, l75, s_i32_2, l4, host)?;
            l81 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l82 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
                    l85 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l81, 12u32)?;
                    l86 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store8(vm, 0, l87, 0u32, l82)?;
                    ops::i32_store(vm, 0, l87, 4u32, l84)?;
                    ops::i32_store(vm, 0, l87, 8u32, l85)?;
                    ops::i32_store(vm, 0, l87, 12u32, l86)?;
                    l88 = l87;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l88);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
            l89 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, 6i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, s_i64_0, host)?;
            l90 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l90, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l55, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l90, s_i32_1, host)?;
            l91 = l89;
            s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
            l92 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
            l93 = s_i32_0;
            l94 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l94, l93) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l92, ops::i32_mul(l94, 4i32)), 0u32)?;
                    l95 = s_i32_0;
                    'blk_11: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l90, l95, host)?;
                    }
                    l94 = ops::i32_add(l94, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l90, s_i32_1, host)?;
            l96 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l90, host)?;
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l81, 8u32)?;
            l98 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i32_store8(vm, 0, l101, 0u32, l96)?;
            ops::i32_store(vm, 0, l101, 4u32, l97)?;
            ops::i32_store(vm, 0, l101, 8u32, l98)?;
            ops::i32_store(vm, 0, l101, 12u32, l100)?;
            l102 = l101;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l102);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l103 = s_i32_1;
    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
    ops::i32_store(vm, 0, l103, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l103, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l103, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l53, l103, host)?;
    l104 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, 1i32, host)?;
            l105 = s_i32_0;
            vm.deduct_1(host)?;
            l106 = l1;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l19, 1i64, host)?;
            l107 = s_i64_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l108 = s_i32_1;
            vm.memory_copy(0, 0, l108, l106, 44i32, host)?;
            ops::i64_store(vm, 0, l108, 0u32, l107)?;
            s_i32_3 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l105, 0u32)?;
            s_i64_5 = ops::i64_load(vm, 0, l36, 24u32)?;
            s_i64_6 = ops::i64_load(vm, 0, l36, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 20usize, l0, l108, l19, s_i32_3, s_i32_4, s_i64_5, s_i64_6, l4, host)?;
            l109 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l109, 0u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l110 = l109;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l110);
                } else {
                }
            }
            l111 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l105, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, s_i32_0, s_i64_1, host)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l109, 8u32)?;
            l113 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            l115 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i32_store8(vm, 0, l116, 0u32, l111)?;
            ops::i32_store(vm, 0, l116, 4u32, l112)?;
            ops::i32_store(vm, 0, l116, 8u32, l113)?;
            ops::i32_store(vm, 0, l116, 12u32, l115)?;
            l117 = l116;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l117);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l53, 1i32, host)?;
    l118 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l118, 0u32)?;
    l119 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l118, 8u32)?;
    l120 = s_i64_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l121 = s_i32_1;
    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
    ops::i32_store(vm, 0, l121, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l121, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l121, 16u32, 47i32)?;
    ops::i32_store8(vm, 0, l121, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l121, 18u32, 99i32)?;
    ops::i32_store8(vm, 0, l121, 19u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l119, l121, host)?;
    l122 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            l123 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l123, 0u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l124 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                    l126 = l125;
                    l127 = l1;
                    l128 = l19;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l129 = s_i32_0;
                    vm.memory_copy(0, 0, l129, l127, 44i32, host)?;
                    ops::i64_store(vm, 0, l129, 0u32, l128)?;
                    l130 = l129;
                    s_i32_0 = ops::i32_load(vm, 0, l123, 8u32)?;
                    l131 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l132 = s_i32_0;
                    ops::i32_store8(vm, 0, l132, 0u32, l124)?;
                    ops::i32_store(vm, 0, l132, 4u32, l126)?;
                    ops::i32_store(vm, 0, l132, 8u32, l130)?;
                    ops::i32_store(vm, 0, l132, 12u32, l131)?;
                    l133 = l132;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l133);
                } else {
                }
            }
            l134 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l135 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
            ops::i32_store(vm, 0, l136, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l136, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l136, 16u32, l135)?;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l136, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l123, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, s_i32_0, l120, host)?;
            l137 = s_i32_0;
            l138 = l1;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l19, 1i64, host)?;
            l139 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l140 = s_i32_0;
            vm.memory_copy(0, 0, l140, l138, 44i32, host)?;
            ops::i64_store(vm, 0, l140, 0u32, l139)?;
            l141 = l140;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l142 = s_i32_0;
            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
            ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
            l143 = l142;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l144 = s_i32_0;
            ops::i32_store8(vm, 0, l144, 0u32, l134)?;
            ops::i32_store(vm, 0, l144, 4u32, l137)?;
            ops::i32_store(vm, 0, l144, 8u32, l141)?;
            ops::i32_store(vm, 0, l144, 12u32, l143)?;
            l145 = l144;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l145);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l146 = s_i32_1;
    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
    ops::i32_store(vm, 0, l146, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l146, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l146, 16u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l119, l146, host)?;
    l147 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l147, 0u32)?;
    'blk_16: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l148 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l149 = s_i32_0;
            ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
            ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
            l150 = l149;
            l151 = l1;
            l152 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l153 = s_i32_0;
            vm.memory_copy(0, 0, l153, l151, 44i32, host)?;
            ops::i64_store(vm, 0, l153, 0u32, l152)?;
            l154 = l153;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l155 = s_i32_0;
            ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
            ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l156 = s_i32_1;
            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
            ops::i32_store(vm, 0, l156, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l156, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l156, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l156, 24u32, 2838795405354805024i64)?;
            ops::i64_store(vm, 0, l156, 32u32, 7161901152520531744i64)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l157 = s_i32_2;
            ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
            ops::i32_store(vm, 0, l157, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l157, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l157, 16u32, 7526766700062260271i64)?;
            ops::i64_store(vm, 0, l157, 24u32, 7377213017532165729i64)?;
            ops::i64_store(vm, 0, l157, 32u32, 7813874495108834676i64)?;
            ops::i64_store(vm, 0, l157, 40u32, 6998705354682146917i64)?;
            ops::i32_store8(vm, 0, l157, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l157, 49u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l156, l157, host)?;
            l158 = s_i32_1;
            s_i64_1 = ops::i64_load(vm, 0, l36, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l36, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l159 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l160 = s_i32_1;
            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
            ops::i32_store(vm, 0, l160, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l160, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l160, 16u32, l158)?;
            ops::i32_store(vm, 0, l160, 20u32, l159)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l155, l160, host)?;
            l161 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l162 = s_i32_0;
            ops::i32_store8(vm, 0, l162, 0u32, l148)?;
            ops::i32_store(vm, 0, l162, 4u32, l150)?;
            ops::i32_store(vm, 0, l162, 8u32, l154)?;
            ops::i32_store(vm, 0, l162, 12u32, l161)?;
            l163 = l162;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l163);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l147, 4u32)?;
    l164 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l164, 47i32, host)?;
    l165 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l165, 0u32)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l166 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l167 = s_i32_0;
            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
            ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
            l168 = l167;
            l169 = l1;
            l170 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l171 = s_i32_0;
            vm.memory_copy(0, 0, l171, l169, 44i32, host)?;
            ops::i64_store(vm, 0, l171, 0u32, l170)?;
            l172 = l171;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l173 = s_i32_0;
            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
            ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l174 = s_i32_1;
            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
            ops::i32_store(vm, 0, l174, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l174, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l174, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l174, 24u32, 2334956330750470498i64)?;
            ops::i64_store(vm, 0, l174, 32u32, 8463425275436492385i64)?;
            ops::i64_store(vm, 0, l174, 40u32, 7309475734889000048i64)?;
            ops::i32_store8(vm, 0, l174, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l174, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l174, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l174, 51u32, 32i32)?;
            l175 = l174;
            s_i64_1 = ops::i64_load(vm, 0, l36, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l36, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l176 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l177 = s_i32_1;
            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
            ops::i32_store(vm, 0, l177, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l177, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l177, 16u32, l175)?;
            ops::i32_store(vm, 0, l177, 20u32, l176)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l173, l177, host)?;
            l178 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l179 = s_i32_0;
            ops::i32_store8(vm, 0, l179, 0u32, l166)?;
            ops::i32_store(vm, 0, l179, 4u32, l168)?;
            ops::i32_store(vm, 0, l179, 8u32, l172)?;
            ops::i32_store(vm, 0, l179, 12u32, l178)?;
            l180 = l179;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l180);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l36, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l36, 32u32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l181 = s_i32_3;
    ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
    ops::i32_store(vm, 0, l181, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l181, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l181, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l181, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l181, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l181, 19u32, 100i32)?;
    ops::i32_store8(vm, 0, l181, 20u32, 105i32)?;
    ops::i32_store8(vm, 0, l181, 21u32, 110i32)?;
    ops::i32_store8(vm, 0, l181, 22u32, 103i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 26usize, l164, s_i64_1, s_i64_2, l181, host)?;
    l182 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l182, 4u32)?;
    'blk_18: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l183 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l184 = s_i32_0;
            ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
            ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
            l185 = l184;
            l186 = l1;
            l187 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l188 = s_i32_0;
            vm.memory_copy(0, 0, l188, l186, 44i32, host)?;
            ops::i64_store(vm, 0, l188, 0u32, l187)?;
            l189 = l188;
            l190 = l182;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l191 = s_i32_0;
            ops::i32_store8(vm, 0, l191, 0u32, l183)?;
            ops::i32_store(vm, 0, l191, 4u32, l185)?;
            ops::i32_store(vm, 0, l191, 8u32, l189)?;
            ops::i32_store(vm, 0, l191, 12u32, l190)?;
            l192 = l191;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l192);
        } else {
        }
    }
    l193 = 1i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
    l194 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l195 = s_i32_0;
    ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
    ops::i32_store(vm, 0, l195, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l195, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l195, 16u32, l194)?;
    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l195, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, l164, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, s_i32_0, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, s_i32_0, l120, host)?;
    l196 = s_i32_0;
    l197 = l1;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l19, 1i64, host)?;
    l198 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l199 = s_i32_0;
    vm.memory_copy(0, 0, l199, l197, 44i32, host)?;
    ops::i64_store(vm, 0, l199, 0u32, l198)?;
    l200 = l199;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l201 = s_i32_0;
    ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
    ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
    l202 = l201;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l203 = s_i32_0;
    ops::i32_store8(vm, 0, l203, 0u32, l193)?;
    ops::i32_store(vm, 0, l203, 4u32, l196)?;
    ops::i32_store(vm, 0, l203, 8u32, l200)?;
    ops::i32_store(vm, 0, l203, 12u32, l202)?;
    l204 = l203;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l204);
    }

    #[inline(never)]
    pub fn f_a350e6fbefcb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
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
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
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
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    l9 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l10 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_1;
            }
            s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 2usize, l0, s_i64_1, 0i64, 0i32, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    l15 = l2;
                    l16 = l9;
                    s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
                    l17 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l18 = s_i32_0;
                    vm.memory_copy(0, 0, l18, l16, 44i32, host)?;
                    ops::i64_store(vm, 0, l18, 0u32, l17)?;
                    l19 = l18;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 24u32)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l12)?;
                    ops::i32_store(vm, 0, l21, 4u32, l14)?;
                    ops::i64_store(vm, 0, l21, 8u32, l15)?;
                    ops::i32_store(vm, 0, l21, 16u32, l19)?;
                    ops::i32_store(vm, 0, l21, 20u32, l20)?;
                    l22 = l21;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l22);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_4: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l23 = 0i32;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    l24 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l25 = s_i32_1;
                    ops::i32_store8(vm, 0, l25, 0u32, l23)?;
                    ops::i32_store(vm, 0, l25, 4u32, l24)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, l25, host)?;
                } else {
                }
            }
            l26 = l9;
            s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
            l27 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l28 = s_i32_0;
            vm.memory_copy(0, 0, l28, l26, 44i32, host)?;
            ops::i64_store(vm, 0, l28, 0u32, l27)?;
            l9 = l28;
            s_i64_0 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_5: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    l32 = l2;
                    l33 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
                    l35 = s_i32_1;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 36i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 36i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l35, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l35, 24u32, 2334393380931266848i64)?;
                    ops::i64_store(vm, 0, l35, 32u32, 2334393381065944946i64)?;
                    ops::i64_store(vm, 0, l35, 40u32, 7453010382200861811i64)?;
                    ops::i32_store8(vm, 0, l35, 48u32, 32i32)?;
                    ops::i32_store8(vm, 0, l35, 49u32, 97i32)?;
                    ops::i32_store8(vm, 0, l35, 50u32, 116i32)?;
                    ops::i32_store8(vm, 0, l35, 51u32, 32i32)?;
                    l36 = l35;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
                    l37 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l38 = s_i32_1;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l38, 16u32, l36)?;
                    ops::i32_store(vm, 0, l38, 20u32, l37)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l34, l38, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l29)?;
                    ops::i32_store(vm, 0, l40, 4u32, l31)?;
                    ops::i64_store(vm, 0, l40, 8u32, l32)?;
                    ops::i32_store(vm, 0, l40, 16u32, l33)?;
                    ops::i32_store(vm, 0, l40, 20u32, l39)?;
                    l41 = l40;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l41);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
            l42 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l42, 24u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, l2) != 0 {
                    l43 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    l45 = l44;
                    l46 = l2;
                    l47 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 54i32, host)?;
                    l49 = s_i32_1;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l49, 16u32, 7596496602415265101i64)?;
                    ops::i64_store(vm, 0, l49, 24u32, 7956009438192625006i64)?;
                    ops::i64_store(vm, 0, l49, 32u32, 7956018264456437861i64)?;
                    ops::i64_store(vm, 0, l49, 40u32, 7598824234171965541i64)?;
                    ops::i32_store8(vm, 0, l49, 48u32, 110i32)?;
                    ops::i32_store8(vm, 0, l49, 49u32, 103i32)?;
                    ops::i32_store8(vm, 0, l49, 50u32, 32i32)?;
                    ops::i32_store8(vm, 0, l49, 51u32, 97i32)?;
                    ops::i32_store8(vm, 0, l49, 52u32, 116i32)?;
                    ops::i32_store8(vm, 0, l49, 53u32, 32i32)?;
                    l50 = l49;
                    vm.deduct_1(host)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
                    l51 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 42i32, host)?;
                    l52 = s_i32_1;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 7305437230073736480i64)?;
                    ops::i64_store(vm, 0, l52, 24u32, 2338340626399914343i64)?;
                    ops::i64_store(vm, 0, l52, 32u32, 2336927441918127970i64)?;
                    ops::i32_store8(vm, 0, l52, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l52, 41u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l53 = s_i32_2;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 7308895158390973806i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 7310589476884867360i64)?;
                    ops::i64_store(vm, 0, l53, 32u32, 7813572869471084644i64)?;
                    ops::i32_store8(vm, 0, l53, 40u32, 117i32)?;
                    ops::i32_store8(vm, 0, l53, 41u32, 109i32)?;
                    ops::i32_store8(vm, 0, l53, 42u32, 110i32)?;
                    ops::i32_store8(vm, 0, l53, 43u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l52, l53, host)?;
                    l54 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l4, host)?;
                    l55 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
                    l56 = s_i32_1;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l56, 16u32, 7021238401289103392i64)?;
                    ops::i64_store(vm, 0, l56, 24u32, 7885647255505692003i64)?;
                    ops::i64_store(vm, 0, l56, 32u32, 2336925607749706528i64)?;
                    l57 = l56;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l3, host)?;
                    l58 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
                    l59 = s_i32_1;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l59, 16u32, 41i32)?;
                    l60 = l59;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l61 = s_i32_1;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 7i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l61, 16u32, l50)?;
                    ops::i32_store(vm, 0, l61, 20u32, l51)?;
                    ops::i32_store(vm, 0, l61, 24u32, l54)?;
                    ops::i32_store(vm, 0, l61, 28u32, l55)?;
                    ops::i32_store(vm, 0, l61, 32u32, l57)?;
                    ops::i32_store(vm, 0, l61, 36u32, l58)?;
                    ops::i32_store(vm, 0, l61, 40u32, l60)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l61, host)?;
                    l62 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store8(vm, 0, l63, 0u32, l43)?;
                    ops::i32_store(vm, 0, l63, 4u32, l45)?;
                    ops::i64_store(vm, 0, l63, 8u32, l46)?;
                    ops::i32_store(vm, 0, l63, 16u32, l47)?;
                    ops::i32_store(vm, 0, l63, 20u32, l62)?;
                    l64 = l63;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l64);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l65 = l9;
                    s_i64_0 = ops::i64_load(vm, 0, l9, 0u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, 1i64, host)?;
                    l66 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l67 = s_i32_0;
                    vm.memory_copy(0, 0, l67, l65, 44i32, host)?;
                    ops::i64_store(vm, 0, l67, 0u32, l66)?;
                    l9 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l10, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                    'blk_8: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                            ops::i32_store(vm, 0, l70, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l70, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l70, 16u32, l69)?;
                            s_i32_0 = l70;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l68, host)?;
                        }
                    }
                    l71 = s_i32_0;
                    l72 = 1i32;
                    l73 = l71;
                    s_i64_0 = ops::i64_load(vm, 0, l42, 24u32)?;
                    l74 = s_i64_0;
                    l75 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    l77 = l76;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store8(vm, 0, l78, 0u32, l72)?;
                    ops::i32_store(vm, 0, l78, 4u32, l73)?;
                    ops::i64_store(vm, 0, l78, 8u32, l74)?;
                    ops::i32_store(vm, 0, l78, 16u32, l75)?;
                    ops::i32_store(vm, 0, l78, 20u32, l77)?;
                    l79 = l78;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l79);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l80 = l9;
                    s_i64_0 = ops::i64_load(vm, 0, l9, 0u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, 1i64, host)?;
                    l81 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l82 = s_i32_0;
                    vm.memory_copy(0, 0, l82, l80, 44i32, host)?;
                    ops::i64_store(vm, 0, l82, 0u32, l81)?;
                    l9 = l82;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l0, l9, l7, host)?;
            l83 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l84 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    l86 = l85;
                    l87 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
                    l88 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l83, 12u32)?;
                    l89 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store8(vm, 0, l90, 0u32, l84)?;
                    ops::i32_store(vm, 0, l90, 4u32, l86)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l90, 8u32, l87)?;
                    ops::i32_store(vm, 0, l90, 16u32, l88)?;
                    ops::i32_store(vm, 0, l90, 20u32, l89)?;
                    l91 = l90;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l91);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
            l92 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l92, host)?;
            l93 = s_i32_1;
            l94 = l92;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l95 = s_i32_1;
            ops::i32_store8(vm, 0, l95, 0u32, l93)?;
            ops::i32_store(vm, 0, l95, 4u32, l94)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l10, l95, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
            l9 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l9, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_11: {
                if ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l9, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l96 = l9;
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l9, 0u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, s_i64_0, 1i64, host)?;
                    l97 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                    l98 = s_i32_0;
                    vm.memory_copy(0, 0, l98, l96, 44i32, host)?;
                    ops::i64_store(vm, 0, l98, 0u32, l97)?;
                    l9 = l98;
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l99 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l100 = s_i32_0;
    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
    l101 = l100;
    l102 = l2;
    l103 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
    l104 = s_i32_0;
    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
    ops::i32_store(vm, 0, l104, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l104, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l104, 16u32, 7018969289221893717i64)?;
    ops::i32_store8(vm, 0, l104, 24u32, 98i32)?;
    ops::i32_store8(vm, 0, l104, 25u32, 108i32)?;
    ops::i32_store8(vm, 0, l104, 26u32, 101i32)?;
    l105 = l104;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l106 = s_i32_0;
    ops::i32_store8(vm, 0, l106, 0u32, l99)?;
    ops::i32_store(vm, 0, l106, 4u32, l101)?;
    ops::i64_store(vm, 0, l106, 8u32, l102)?;
    ops::i32_store(vm, 0, l106, 16u32, l103)?;
    ops::i32_store(vm, 0, l106, 20u32, l105)?;
    l107 = l106;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l107);
    }

    #[inline(never)]
    pub fn f_ae86243a8a4f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i64, p6: i64, p7: i64, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
    let mut l7: i64 = p7;
    let mut l8: i32 = p8;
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
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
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
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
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
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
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
    let mut l119: i64 = 0i64;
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
    let mut l133: i64 = 0i64;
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
    let mut l144: i64 = 0i64;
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
    let mut l156: i64 = 0i64;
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
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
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
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i64 = 0i64;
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
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l9 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l1, 32u32)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_5;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
    l11 = s_i32_6;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 18i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 18i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l11, 16u32, 8223684444468047465i64)?;
    ops::i64_store(vm, 0, l11, 24u32, 6998705345823798639i64)?;
    ops::i32_store8(vm, 0, l11, 32u32, 116i32)?;
    ops::i32_store8(vm, 0, l11, 33u32, 32i32)?;
    l12 = l11;
    s_i32_6 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
    l13 = s_i32_6;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l14 = s_i32_6;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l14, 16u32, l12)?;
    ops::i32_store(vm, 0, l14, 20u32, l13)?;
    s_i32_5 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l10, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 4usize, l0, s_i64_1, l4, l5, s_i32_4, s_i32_5, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = l2;
            l20 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l16)?;
            ops::i32_store(vm, 0, l22, 4u32, l18)?;
            ops::i64_store(vm, 0, l22, 8u32, l19)?;
            ops::i32_store(vm, 0, l22, 16u32, l20)?;
            ops::i32_store(vm, 0, l22, 20u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l9)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    l24 = s_i32_0;
    l26 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
    l27 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l28 = s_i32_1;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l28, 16u32, l27)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l24, l28, host)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l30 = s_i32_0;
    vm.memory_copy(0, 0, l30, l26, 44i32, host)?;
    ops::i32_store(vm, 0, l30, 8u32, l29)?;
    l25 = l30;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 8i64, host)?;
    l31 = s_i32_0;
    l32 = l2;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_2;
            }
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l25, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_4;
                    }
                    s_i64_1 = ops::i64_load(vm, 0, l25, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                    l33 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l33, 32u32)?;
                    'blk_6: {
                        if ops::i64_le_u(s_i64_0, l4) != 0 {
                            break 'blk_4;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            break 'blk_4;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l33, 24u32)?;
                    'blk_8: {
                        if ops::i64_le_u(s_i64_0, l32) != 0 {
                            l34 = l25;
                            l35 = l24;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l36 = s_i32_0;
                            vm.memory_copy(0, 0, l36, l34, 44i32, host)?;
                            ops::i32_store(vm, 0, l36, 8u32, l35)?;
                            l25 = l36;
                            l37 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            l39 = l38;
                            l40 = l2;
                            l41 = l25;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
                            l43 = s_i32_1;
                            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                            ops::i32_store(vm, 0, l43, 4u32, 26i32)?;
                            ops::i32_store(vm, 0, l43, 8u32, 26i32)?;
                            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l43, 16u32, 2338615488418770755i64)?;
                            ops::i64_store(vm, 0, l43, 24u32, 7863396431329193577i64)?;
                            ops::i64_store(vm, 0, l43, 32u32, 7956009159025257589i64)?;
                            ops::i32_store8(vm, 0, l43, 40u32, 101i32)?;
                            ops::i32_store8(vm, 0, l43, 41u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                            l44 = s_i32_2;
                            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                            ops::i32_store(vm, 0, l44, 4u32, 18i32)?;
                            ops::i32_store(vm, 0, l44, 8u32, 18i32)?;
                            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l44, 16u32, 8223684444468047465i64)?;
                            ops::i64_store(vm, 0, l44, 24u32, 6998705345823798639i64)?;
                            ops::i32_store8(vm, 0, l44, 32u32, 116i32)?;
                            ops::i32_store8(vm, 0, l44, 33u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l43, l44, host)?;
                            l45 = s_i32_1;
                            s_i64_1 = ops::i64_load(vm, 0, l33, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l33, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_1, s_i64_2, host)?;
                            l46 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
                            l47 = s_i32_1;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 25i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 25i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l47, 16u32, 8391086215246736672i64)?;
                            ops::i64_store(vm, 0, l47, 24u32, 6998715244498678369i64)?;
                            ops::i64_store(vm, 0, l47, 32u32, 7956009103424581152i64)?;
                            ops::i32_store8(vm, 0, l47, 40u32, 101i32)?;
                            l48 = l47;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                            l49 = s_i32_1;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l49, 16u32, l45)?;
                            ops::i32_store(vm, 0, l49, 20u32, l46)?;
                            ops::i32_store(vm, 0, l49, 24u32, l48)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l42, l49, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store8(vm, 0, l51, 0u32, l37)?;
                            ops::i32_store(vm, 0, l51, 4u32, l39)?;
                            ops::i64_store(vm, 0, l51, 8u32, l40)?;
                            ops::i32_store(vm, 0, l51, 16u32, l41)?;
                            ops::i32_store(vm, 0, l51, 20u32, l50)?;
                            l52 = l51;
                            vm.set_mapped_i32(g_map, 0usize, l9)?;
                            return Ok(l52);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l33, 32u32)?;
                    'blk_9: {
                        if ops::i64_ne(s_i64_0, l5) != 0 {
                            l53 = l25;
                            l54 = l24;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l55 = s_i32_0;
                            vm.memory_copy(0, 0, l55, l53, 44i32, host)?;
                            ops::i32_store(vm, 0, l55, 8u32, l54)?;
                            l25 = l55;
                            l56 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            l58 = l57;
                            l59 = l2;
                            l60 = l25;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
                            l62 = s_i32_1;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 26i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 26i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l62, 16u32, 2334106421097295433i64)?;
                            ops::i64_store(vm, 0, l62, 24u32, 2338615488418770787i64)?;
                            ops::i64_store(vm, 0, l62, 32u32, 8386111998636879465i64)?;
                            ops::i32_store8(vm, 0, l62, 40u32, 105i32)?;
                            ops::i32_store8(vm, 0, l62, 41u32, 111i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
                            l63 = s_i32_2;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l63, 16u32, 7306080439996325998i64)?;
                            ops::i64_store(vm, 0, l63, 24u32, 2334393380931266848i64)?;
                            ops::i64_store(vm, 0, l63, 32u32, 2334393381065944946i64)?;
                            ops::i32_store8(vm, 0, l63, 40u32, 97i32)?;
                            ops::i32_store8(vm, 0, l63, 41u32, 116i32)?;
                            ops::i32_store8(vm, 0, l63, 42u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
                            l64 = s_i32_1;
                            s_i64_1 = ops::i64_load(vm, 0, l33, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l33, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_1, s_i64_2, host)?;
                            l65 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                            l66 = s_i32_1;
                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                            ops::i32_store(vm, 0, l66, 4u32, 18i32)?;
                            ops::i32_store(vm, 0, l66, 8u32, 18i32)?;
                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l66, 16u32, 8386658464824633376i64)?;
                            ops::i64_store(vm, 0, l66, 24u32, 7887329548069528677i64)?;
                            ops::i32_store8(vm, 0, l66, 32u32, 110i32)?;
                            ops::i32_store8(vm, 0, l66, 33u32, 32i32)?;
                            l67 = l66;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l5, host)?;
                            l68 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                            l69 = s_i32_1;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l69, 16u32, 41i32)?;
                            l70 = l69;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                            l71 = s_i32_1;
                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                            ops::i32_store(vm, 0, l71, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l71, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l71, 16u32, l64)?;
                            ops::i32_store(vm, 0, l71, 20u32, l65)?;
                            ops::i32_store(vm, 0, l71, 24u32, l67)?;
                            ops::i32_store(vm, 0, l71, 28u32, l68)?;
                            ops::i32_store(vm, 0, l71, 32u32, l70)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l61, l71, host)?;
                            l72 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store8(vm, 0, l73, 0u32, l56)?;
                            ops::i32_store(vm, 0, l73, 4u32, l58)?;
                            ops::i64_store(vm, 0, l73, 8u32, l59)?;
                            ops::i32_store(vm, 0, l73, 16u32, l60)?;
                            ops::i32_store(vm, 0, l73, 20u32, l72)?;
                            l74 = l73;
                            vm.set_mapped_i32(g_map, 0usize, l9)?;
                            return Ok(l74);
                        } else {
                        }
                    }
                    s_i64_1 = ops::i64_load(vm, 0, l25, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l0, s_i64_1, l4, 0i32, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l76 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l77 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                            l78 = l77;
                            l79 = l2;
                            l80 = l25;
                            s_i64_0 = ops::i64_load(vm, 0, l75, 16u32)?;
                            l81 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l82 = s_i32_0;
                            vm.memory_copy(0, 0, l82, l80, 44i32, host)?;
                            ops::i64_store(vm, 0, l82, 0u32, l81)?;
                            l83 = l82;
                            l84 = l24;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l85 = s_i32_0;
                            vm.memory_copy(0, 0, l85, l83, 44i32, host)?;
                            ops::i32_store(vm, 0, l85, 8u32, l84)?;
                            l86 = l85;
                            s_i32_0 = ops::i32_load(vm, 0, l75, 24u32)?;
                            l87 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l88 = s_i32_0;
                            ops::i32_store8(vm, 0, l88, 0u32, l76)?;
                            ops::i32_store(vm, 0, l88, 4u32, l78)?;
                            ops::i64_store(vm, 0, l88, 8u32, l79)?;
                            ops::i32_store(vm, 0, l88, 16u32, l86)?;
                            ops::i32_store(vm, 0, l88, 20u32, l87)?;
                            l89 = l88;
                            vm.set_mapped_i32(g_map, 0usize, l9)?;
                            return Ok(l89);
                        } else {
                        }
                    }
                    l90 = 0i32;
                    s_i32_1 = ops::i32_load(vm, 0, l75, 4u32)?;
                    vm.deduct_1(host)?;
                    l91 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l92 = s_i32_1;
                    ops::i32_store8(vm, 0, l92, 0u32, l90)?;
                    ops::i32_store(vm, 0, l92, 4u32, l91)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l31, l92, host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l75, 16u32)?;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, s_i64_1, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
                    l32 = s_i64_0;
                    l93 = l25;
                    s_i64_0 = ops::i64_load(vm, 0, l75, 16u32)?;
                    l94 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l95 = s_i32_0;
                    vm.memory_copy(0, 0, l95, l93, 44i32, host)?;
                    ops::i64_store(vm, 0, l95, 0u32, l94)?;
                    l25 = l95;
                    break 'blk_4;
                    break 'blk_5;
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l25, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_11: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l96 = l25;
                    l97 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l98 = s_i32_0;
                    vm.memory_copy(0, 0, l98, l96, 44i32, host)?;
                    ops::i32_store(vm, 0, l98, 8u32, l97)?;
                    l25 = l98;
                    l99 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    l101 = l100;
                    l102 = l2;
                    l103 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l104 = s_i32_0;
                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
                    l105 = s_i32_1;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 36i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 36i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l105, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l105, 24u32, 2334393380931266848i64)?;
                    ops::i64_store(vm, 0, l105, 32u32, 2334393381065944946i64)?;
                    ops::i64_store(vm, 0, l105, 40u32, 7453010382200861811i64)?;
                    ops::i32_store8(vm, 0, l105, 48u32, 32i32)?;
                    ops::i32_store8(vm, 0, l105, 49u32, 97i32)?;
                    ops::i32_store8(vm, 0, l105, 50u32, 116i32)?;
                    ops::i32_store8(vm, 0, l105, 51u32, 32i32)?;
                    l106 = l105;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
                    l107 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l108 = s_i32_1;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l108, 16u32, l106)?;
                    ops::i32_store(vm, 0, l108, 20u32, l107)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l104, l108, host)?;
                    l109 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store8(vm, 0, l110, 0u32, l99)?;
                    ops::i32_store(vm, 0, l110, 4u32, l101)?;
                    ops::i64_store(vm, 0, l110, 8u32, l102)?;
                    ops::i32_store(vm, 0, l110, 16u32, l103)?;
                    ops::i32_store(vm, 0, l110, 20u32, l109)?;
                    l111 = l110;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l111);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l25, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l112, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l112, 32u32)?;
                    s_i32_0 = ops::i64_eq(s_i64_0, l4);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l112, 24u32)?;
                    'blk_14: {
                        if ops::i64_le_u(s_i64_0, l32) != 0 {
                            l113 = l25;
                            l114 = l24;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l115 = s_i32_0;
                            vm.memory_copy(0, 0, l115, l113, 44i32, host)?;
                            ops::i32_store(vm, 0, l115, 8u32, l114)?;
                            l25 = l115;
                            l116 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l117 = s_i32_0;
                            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                            l118 = l117;
                            l119 = l2;
                            l120 = l25;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 42i32, host)?;
                            l122 = s_i32_1;
                            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                            ops::i32_store(vm, 0, l122, 4u32, 26i32)?;
                            ops::i32_store(vm, 0, l122, 8u32, 26i32)?;
                            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l122, 16u32, 2334956331002195011i64)?;
                            ops::i64_store(vm, 0, l122, 24u32, 7863397576855747879i64)?;
                            ops::i64_store(vm, 0, l122, 32u32, 7956009159025257589i64)?;
                            ops::i32_store8(vm, 0, l122, 40u32, 101i32)?;
                            ops::i32_store8(vm, 0, l122, 41u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                            l123 = s_i32_2;
                            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                            ops::i32_store(vm, 0, l123, 4u32, 18i32)?;
                            ops::i32_store(vm, 0, l123, 8u32, 18i32)?;
                            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l123, 16u32, 8223684444468047465i64)?;
                            ops::i64_store(vm, 0, l123, 24u32, 6998705345823798639i64)?;
                            ops::i32_store8(vm, 0, l123, 32u32, 116i32)?;
                            ops::i32_store8(vm, 0, l123, 33u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l122, l123, host)?;
                            l124 = s_i32_1;
                            s_i64_1 = ops::i64_load(vm, 0, l112, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l112, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_1, s_i64_2, host)?;
                            l125 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
                            l126 = s_i32_1;
                            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                            ops::i32_store(vm, 0, l126, 4u32, 27i32)?;
                            ops::i32_store(vm, 0, l126, 8u32, 27i32)?;
                            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l126, 16u32, 8391086215246736672i64)?;
                            ops::i64_store(vm, 0, l126, 24u32, 7575175996802101857i64)?;
                            ops::i64_store(vm, 0, l126, 32u32, 7791348814595519348i64)?;
                            ops::i32_store8(vm, 0, l126, 40u32, 105i32)?;
                            ops::i32_store8(vm, 0, l126, 41u32, 110i32)?;
                            ops::i32_store8(vm, 0, l126, 42u32, 101i32)?;
                            l127 = l126;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                            l128 = s_i32_1;
                            ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                            ops::i32_store(vm, 0, l128, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l128, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l128, 16u32, l124)?;
                            ops::i32_store(vm, 0, l128, 20u32, l125)?;
                            ops::i32_store(vm, 0, l128, 24u32, l127)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l121, l128, host)?;
                            l129 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l130 = s_i32_0;
                            ops::i32_store8(vm, 0, l130, 0u32, l116)?;
                            ops::i32_store(vm, 0, l130, 4u32, l118)?;
                            ops::i64_store(vm, 0, l130, 8u32, l119)?;
                            ops::i32_store(vm, 0, l130, 16u32, l120)?;
                            ops::i32_store(vm, 0, l130, 20u32, l129)?;
                            l131 = l130;
                            vm.set_mapped_i32(g_map, 0usize, l9)?;
                            return Ok(l131);
                        } else {
                        }
                    }
                    l132 = l25;
                    s_i64_0 = ops::i64_load(vm, 0, l25, 0u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, s_i64_0, 1i64, host)?;
                    l133 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l134 = s_i32_0;
                    vm.memory_copy(0, 0, l134, l132, 44i32, host)?;
                    ops::i64_store(vm, 0, l134, 0u32, l133)?;
                    l135 = l134;
                    l136 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l137 = s_i32_0;
                    vm.memory_copy(0, 0, l137, l135, 44i32, host)?;
                    ops::i32_store(vm, 0, l137, 8u32, l136)?;
                    l25 = l137;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l31, host)?;
                    l138 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l138, 4u32)?;
                    'blk_15: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                            l139 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                            l140 = s_i32_0;
                            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                            ops::i32_store(vm, 0, l140, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l140, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l140, 16u32, l139)?;
                            s_i32_0 = l140;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l138, host)?;
                        }
                    }
                    l141 = s_i32_0;
                    l142 = 1i32;
                    l143 = l141;
                    s_i64_0 = ops::i64_load(vm, 0, l112, 24u32)?;
                    l144 = s_i64_0;
                    l145 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l146 = s_i32_0;
                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                    ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                    l147 = l146;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l148 = s_i32_0;
                    ops::i32_store8(vm, 0, l148, 0u32, l142)?;
                    ops::i32_store(vm, 0, l148, 4u32, l143)?;
                    ops::i64_store(vm, 0, l148, 8u32, l144)?;
                    ops::i32_store(vm, 0, l148, 16u32, l145)?;
                    ops::i32_store(vm, 0, l148, 20u32, l147)?;
                    l149 = l148;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l149);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l112, 24u32)?;
            'blk_16: {
                if ops::i64_le_u(s_i64_0, l32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l112, 32u32)?;
                    s_i32_0 = ops::i64_ne(s_i64_0, l5);
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    l150 = l25;
                    l151 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l152 = s_i32_0;
                    vm.memory_copy(0, 0, l152, l150, 44i32, host)?;
                    ops::i32_store(vm, 0, l152, 8u32, l151)?;
                    l25 = l152;
                    l153 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l154 = s_i32_0;
                    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                    ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                    l155 = l154;
                    l156 = l2;
                    l157 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l158 = s_i32_0;
                    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                    ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                    l159 = s_i32_1;
                    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                    ops::i32_store(vm, 0, l159, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l159, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l159, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l159, 24u32, 8386111998636879465i64)?;
                    ops::i64_store(vm, 0, l159, 32u32, 7598538394098888553i64)?;
                    ops::i32_store8(vm, 0, l159, 40u32, 100i32)?;
                    ops::i32_store8(vm, 0, l159, 41u32, 101i32)?;
                    ops::i32_store8(vm, 0, l159, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l159, 43u32, 109i32)?;
                    ops::i32_store8(vm, 0, l159, 44u32, 117i32)?;
                    ops::i32_store8(vm, 0, l159, 45u32, 108i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
                    l160 = s_i32_2;
                    ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                    ops::i32_store(vm, 0, l160, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l160, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l160, 16u32, 2334393380927007092i64)?;
                    ops::i64_store(vm, 0, l160, 24u32, 8223684444468047465i64)?;
                    ops::i64_store(vm, 0, l160, 32u32, 7070762939861726575i64)?;
                    ops::i32_store8(vm, 0, l160, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l160, 41u32, 100i32)?;
                    ops::i32_store8(vm, 0, l160, 42u32, 121i32)?;
                    ops::i32_store8(vm, 0, l160, 43u32, 32i32)?;
                    ops::i32_store8(vm, 0, l160, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l160, 45u32, 116i32)?;
                    ops::i32_store8(vm, 0, l160, 46u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l159, l160, host)?;
                    l161 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l112, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l112, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_1, s_i64_2, host)?;
                    l162 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
                    l163 = s_i32_1;
                    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                    ops::i32_store(vm, 0, l163, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l163, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l163, 16u32, 8386658464824633376i64)?;
                    ops::i64_store(vm, 0, l163, 24u32, 7887329548069528677i64)?;
                    ops::i32_store8(vm, 0, l163, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l163, 33u32, 32i32)?;
                    l164 = l163;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l5, host)?;
                    l165 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                    l166 = s_i32_1;
                    ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                    ops::i32_store(vm, 0, l166, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l166, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l166, 16u32, 7021238401289101356i64)?;
                    ops::i64_store(vm, 0, l166, 24u32, 7885647255505692003i64)?;
                    ops::i64_store(vm, 0, l166, 32u32, 2336925607749706528i64)?;
                    l167 = l166;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l3, host)?;
                    l168 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
                    l169 = s_i32_1;
                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                    ops::i32_store(vm, 0, l169, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l169, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l169, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l169, 24u32, 99i32)?;
                    ops::i32_store8(vm, 0, l169, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l169, 26u32, 108i32)?;
                    ops::i32_store8(vm, 0, l169, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l169, 28u32, 109i32)?;
                    ops::i32_store8(vm, 0, l169, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l169, 30u32, 32i32)?;
                    vm.deduct_1(host)?;
                    l170 = l169;
                    s_i64_1 = ops::i64_load(vm, 0, l112, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_1, host)?;
                    l171 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
                    l172 = s_i32_1;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l172, 16u32, 41i32)?;
                    l173 = l172;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
                    l174 = s_i32_1;
                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                    ops::i32_store(vm, 0, l174, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l174, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l174, 16u32, l161)?;
                    ops::i32_store(vm, 0, l174, 20u32, l162)?;
                    ops::i32_store(vm, 0, l174, 24u32, l164)?;
                    ops::i32_store(vm, 0, l174, 28u32, l165)?;
                    ops::i32_store(vm, 0, l174, 32u32, l167)?;
                    ops::i32_store(vm, 0, l174, 36u32, l168)?;
                    ops::i32_store(vm, 0, l174, 40u32, l170)?;
                    ops::i32_store(vm, 0, l174, 44u32, l171)?;
                    ops::i32_store(vm, 0, l174, 48u32, l173)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l158, l174, host)?;
                    l175 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store8(vm, 0, l176, 0u32, l153)?;
                    ops::i32_store(vm, 0, l176, 4u32, l155)?;
                    ops::i64_store(vm, 0, l176, 8u32, l156)?;
                    ops::i32_store(vm, 0, l176, 16u32, l157)?;
                    ops::i32_store(vm, 0, l176, 20u32, l175)?;
                    l177 = l176;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l177);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l25, 0u32)?;
            l178 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l0, l25, l8, host)?;
            l179 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l179, 0u32)?;
            'blk_18: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l180 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l181 = s_i32_0;
                    ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                    ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                    l182 = l181;
                    l183 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
                    l184 = s_i32_0;
                    l185 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l186 = s_i32_0;
                    vm.memory_copy(0, 0, l186, l184, 44i32, host)?;
                    ops::i32_store(vm, 0, l186, 8u32, l185)?;
                    l187 = l186;
                    s_i32_0 = ops::i32_load(vm, 0, l179, 12u32)?;
                    l188 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l189 = s_i32_0;
                    ops::i32_store8(vm, 0, l189, 0u32, l180)?;
                    ops::i32_store(vm, 0, l189, 4u32, l182)?;
                    ops::i64_store(vm, 0, l189, 8u32, l183)?;
                    ops::i32_store(vm, 0, l189, 16u32, l187)?;
                    ops::i32_store(vm, 0, l189, 20u32, l188)?;
                    l190 = l189;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l190);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l179, 4u32)?;
            l191 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l191, host)?;
            l192 = s_i32_1;
            l193 = l191;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l194 = s_i32_1;
            ops::i32_store8(vm, 0, l194, 0u32, l192)?;
            ops::i32_store(vm, 0, l194, 4u32, l193)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l31, l194, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
            l25 = s_i32_0;
            l195 = l178;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l25, 0u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l195, s_i64_1)) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l195, host)?;
                    l196 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l196, 32u32)?;
                    'blk_21: {
                        if ops::i64_lt_u(s_i64_0, l5) != 0 {
                            l197 = l25;
                            l198 = l24;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                            l199 = s_i32_0;
                            vm.memory_copy(0, 0, l199, l197, 44i32, host)?;
                            ops::i32_store(vm, 0, l199, 8u32, l198)?;
                            l25 = l199;
                            l200 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l201 = s_i32_0;
                            ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
                            ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
                            l202 = l201;
                            l203 = l2;
                            l204 = l25;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l205 = s_i32_0;
                            ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
                            ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
                            l206 = s_i32_1;
                            ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                            ops::i32_store(vm, 0, l206, 4u32, 25i32)?;
                            ops::i32_store(vm, 0, l206, 8u32, 25i32)?;
                            ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l206, 16u32, 7022640593158172483i64)?;
                            ops::i64_store(vm, 0, l206, 24u32, 7956009103274240372i64)?;
                            ops::i64_store(vm, 0, l206, 32u32, 7306080439996325989i64)?;
                            ops::i32_store8(vm, 0, l206, 40u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 39i32, host)?;
                            l207 = s_i32_2;
                            ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
                            ops::i32_store(vm, 0, l207, 4u32, 23i32)?;
                            ops::i32_store(vm, 0, l207, 8u32, 23i32)?;
                            ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l207, 16u32, 8223684444468047465i64)?;
                            ops::i64_store(vm, 0, l207, 24u32, 7070762939861726575i64)?;
                            ops::i32_store8(vm, 0, l207, 32u32, 111i32)?;
                            ops::i32_store8(vm, 0, l207, 33u32, 100i32)?;
                            ops::i32_store8(vm, 0, l207, 34u32, 121i32)?;
                            ops::i32_store8(vm, 0, l207, 35u32, 32i32)?;
                            ops::i32_store8(vm, 0, l207, 36u32, 97i32)?;
                            ops::i32_store8(vm, 0, l207, 37u32, 116i32)?;
                            ops::i32_store8(vm, 0, l207, 38u32, 32i32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l206, l207, host)?;
                            l208 = s_i32_1;
                            s_i64_1 = ops::i64_load(vm, 0, l196, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l196, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, s_i64_1, s_i64_2, host)?;
                            l209 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 46i32, host)?;
                            l210 = s_i32_1;
                            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
                            ops::i32_store(vm, 0, l210, 4u32, 30i32)?;
                            ops::i32_store(vm, 0, l210, 8u32, 30i32)?;
                            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l210, 16u32, 8391086215246736672i64)?;
                            ops::i64_store(vm, 0, l210, 24u32, 7954874742192765281i64)?;
                            ops::i64_store(vm, 0, l210, 32u32, 7142831553559946612i64)?;
                            ops::i32_store8(vm, 0, l210, 40u32, 111i32)?;
                            ops::i32_store8(vm, 0, l210, 41u32, 108i32)?;
                            ops::i32_store8(vm, 0, l210, 42u32, 117i32)?;
                            ops::i32_store8(vm, 0, l210, 43u32, 109i32)?;
                            ops::i32_store8(vm, 0, l210, 44u32, 110i32)?;
                            ops::i32_store8(vm, 0, l210, 45u32, 32i32)?;
                            l211 = l210;
                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l5, host)?;
                            l212 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                            l213 = s_i32_1;
                            ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
                            ops::i32_store(vm, 0, l213, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l213, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l213, 16u32, l208)?;
                            ops::i32_store(vm, 0, l213, 20u32, l209)?;
                            ops::i32_store(vm, 0, l213, 24u32, l211)?;
                            ops::i32_store(vm, 0, l213, 28u32, l212)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l205, l213, host)?;
                            l214 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l215 = s_i32_0;
                            ops::i32_store8(vm, 0, l215, 0u32, l200)?;
                            ops::i32_store(vm, 0, l215, 4u32, l202)?;
                            ops::i64_store(vm, 0, l215, 8u32, l203)?;
                            ops::i32_store(vm, 0, l215, 16u32, l204)?;
                            ops::i32_store(vm, 0, l215, 20u32, l214)?;
                            l216 = l215;
                            vm.set_mapped_i32(g_map, 0usize, l9)?;
                            return Ok(l216);
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l196, 24u32)?;
                    l32 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 15usize, l195, 1i64, host)?;
                    l195 = s_i64_0;
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l217 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l218 = s_i32_0;
    ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
    ops::i32_store(vm, 0, l218, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l218, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
    l219 = l218;
    l220 = l2;
    l221 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
    l222 = s_i32_0;
    ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
    ops::i32_store(vm, 0, l222, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l222, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l222, 16u32, 7018969289221893717i64)?;
    ops::i32_store8(vm, 0, l222, 24u32, 98i32)?;
    ops::i32_store8(vm, 0, l222, 25u32, 108i32)?;
    ops::i32_store8(vm, 0, l222, 26u32, 101i32)?;
    l223 = l222;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l224 = s_i32_0;
    ops::i32_store8(vm, 0, l224, 0u32, l217)?;
    ops::i32_store(vm, 0, l224, 4u32, l219)?;
    ops::i64_store(vm, 0, l224, 8u32, l220)?;
    ops::i32_store(vm, 0, l224, 16u32, l221)?;
    ops::i32_store(vm, 0, l224, 20u32, l223)?;
    l225 = l224;
    vm.set_mapped_i32(g_map, 0usize, l9)?;
    return Ok(l225);
    }

    #[inline(never)]
    pub fn f_41663754a900(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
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
    let mut l67: i64 = 0i64;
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
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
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
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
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
    let mut l119: i64 = 0i64;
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
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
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
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 20u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, s_i32_1, l2, l4, host)?;
    l8 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
    l9 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
    l10 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l9, 4i64, host)?;
    l11 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l9, 8i64, host)?;
    l12 = s_i64_0;
    s_i64_4 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_5 = ops::i32_load(vm, 0, l1, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_i64_i32_ret_i32(vm, c_map, 3usize, l3, l4, l5, l0, s_i64_4, s_i32_5, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l13, 16u32)?;
            l18 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l19 = s_i32_0;
            vm.memory_copy(0, 0, l19, l17, 44i32, host)?;
            ops::i64_store(vm, 0, l19, 0u32, l18)?;
            l20 = l19;
            s_i32_0 = ops::i32_load(vm, 0, l13, 24u32)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l14)?;
            ops::i32_store(vm, 0, l22, 4u32, l16)?;
            ops::i32_store(vm, 0, l22, 8u32, l20)?;
            ops::i32_store(vm, 0, l22, 12u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l24 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l13, 8u32)?;
    l25 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l13, 16u32)?;
    l26 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 16i64, host)?;
    l27 = s_i32_0;
    l28 = 0i64;
    l29 = l4;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 6usize, l0, l26, 0i64, 0i32, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    l34 = l1;
                    s_i64_0 = ops::i64_load(vm, 0, l30, 16u32)?;
                    l35 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l36 = s_i32_0;
                    vm.memory_copy(0, 0, l36, l34, 44i32, host)?;
                    ops::i64_store(vm, 0, l36, 0u32, l35)?;
                    l37 = l36;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 24u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l31)?;
                    ops::i32_store(vm, 0, l39, 4u32, l33)?;
                    ops::i32_store(vm, 0, l39, 8u32, l37)?;
                    ops::i32_store(vm, 0, l39, 12u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l40);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l30, 16u32)?;
            l26 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_5: {
                if ops::i64_ge_u(l26, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l41 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    l43 = l42;
                    l44 = l1;
                    l45 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l46 = s_i32_0;
                    vm.memory_copy(0, 0, l46, l44, 44i32, host)?;
                    ops::i64_store(vm, 0, l46, 0u32, l45)?;
                    l47 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l49 = s_i32_1;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l49, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l49, 24u32, 7309464379114465056i64)?;
                    ops::i32_store8(vm, 0, l49, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l49, 33u32, 105i32)?;
                    ops::i32_store8(vm, 0, l49, 34u32, 110i32)?;
                    ops::i32_store8(vm, 0, l49, 35u32, 103i32)?;
                    ops::i32_store8(vm, 0, l49, 36u32, 32i32)?;
                    ops::i32_store8(vm, 0, l49, 37u32, 105i32)?;
                    ops::i32_store8(vm, 0, l49, 38u32, 110i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 34i32, host)?;
                    l50 = s_i32_2;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 8462107708318706028i64)?;
                    ops::i64_store(vm, 0, l50, 24u32, 7237111017487886708i64)?;
                    ops::i32_store8(vm, 0, l50, 32u32, 121i32)?;
                    ops::i32_store8(vm, 0, l50, 33u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l49, l50, host)?;
                    l51 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                    l52 = s_i32_1;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l52, 16u32, 102i32)?;
                    ops::i32_store8(vm, 0, l52, 17u32, 111i32)?;
                    ops::i32_store8(vm, 0, l52, 18u32, 114i32)?;
                    ops::i32_store8(vm, 0, l52, 19u32, 32i32)?;
                    ops::i32_store8(vm, 0, l52, 20u32, 39i32)?;
                    l53 = l52;
                    l54 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 30i32, host)?;
                    l55 = s_i32_1;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l55, 16u32, 7598824234171965479i64)?;
                    ops::i32_store8(vm, 0, l55, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l55, 25u32, 103i32)?;
                    ops::i32_store8(vm, 0, l55, 26u32, 32i32)?;
                    ops::i32_store8(vm, 0, l55, 27u32, 97i32)?;
                    ops::i32_store8(vm, 0, l55, 28u32, 116i32)?;
                    ops::i32_store8(vm, 0, l55, 29u32, 32i32)?;
                    l56 = l55;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l4, l5, host)?;
                    l57 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                    l58 = s_i32_1;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l58, 16u32, l51)?;
                    ops::i32_store(vm, 0, l58, 20u32, l53)?;
                    ops::i32_store(vm, 0, l58, 24u32, l54)?;
                    ops::i32_store(vm, 0, l58, 28u32, l56)?;
                    ops::i32_store(vm, 0, l58, 32u32, l57)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l48, l58, host)?;
                    l59 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store8(vm, 0, l60, 0u32, l41)?;
                    ops::i32_store(vm, 0, l60, 4u32, l43)?;
                    ops::i32_store(vm, 0, l60, 8u32, l47)?;
                    ops::i32_store(vm, 0, l60, 12u32, l59)?;
                    l61 = l60;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l61);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l26, host)?;
            l62 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l62, 24u32)?;
            'blk_6: {
                if ops::i64_gt_u(s_i64_0, l4) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l62, 32u32)?;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, l11);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l63 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l64 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    l66 = l1;
                    l67 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l68 = s_i32_0;
                    vm.memory_copy(0, 0, l68, l66, 44i32, host)?;
                    ops::i64_store(vm, 0, l68, 0u32, l67)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 45i32, host)?;
                    l71 = s_i32_1;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 29i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 29i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l71, 16u32, 7310579615589884240i64)?;
                    ops::i64_store(vm, 0, l71, 24u32, 8243105062447492978i64)?;
                    ops::i64_store(vm, 0, l71, 32u32, 8461816698665657120i64)?;
                    ops::i32_store8(vm, 0, l71, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l71, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l71, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l71, 43u32, 111i32)?;
                    ops::i32_store8(vm, 0, l71, 44u32, 110i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l72 = s_i32_2;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7813297991614162464i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 8391736016635260521i64)?;
                    ops::i32_store8(vm, 0, l72, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l72, 33u32, 110i32)?;
                    ops::i32_store8(vm, 0, l72, 34u32, 101i32)?;
                    ops::i32_store8(vm, 0, l72, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l72, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l72, 37u32, 116i32)?;
                    ops::i32_store8(vm, 0, l72, 38u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l71, l72, host)?;
                    l73 = s_i32_1;
                    s_i64_1 = ops::i64_load(vm, 0, l62, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l62, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, s_i64_1, s_i64_2, host)?;
                    l74 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 53i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 37i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 37i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 7305437230073736480i64)?;
                    ops::i64_store(vm, 0, l75, 24u32, 7310589476884867360i64)?;
                    ops::i64_store(vm, 0, l75, 32u32, 2338600898448859236i64)?;
                    ops::i64_store(vm, 0, l75, 40u32, 8026294645428413804i64)?;
                    ops::i32_store8(vm, 0, l75, 48u32, 108i32)?;
                    ops::i32_store8(vm, 0, l75, 49u32, 117i32)?;
                    ops::i32_store8(vm, 0, l75, 50u32, 109i32)?;
                    ops::i32_store8(vm, 0, l75, 51u32, 110i32)?;
                    ops::i32_store8(vm, 0, l75, 52u32, 32i32)?;
                    l76 = l75;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 11usize, l11, host)?;
                    l77 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l78 = s_i32_1;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l78, 16u32, l73)?;
                    ops::i32_store(vm, 0, l78, 20u32, l74)?;
                    ops::i32_store(vm, 0, l78, 24u32, l76)?;
                    ops::i32_store(vm, 0, l78, 28u32, l77)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l70, l78, host)?;
                    l79 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store8(vm, 0, l80, 0u32, l63)?;
                    ops::i32_store(vm, 0, l80, 4u32, l65)?;
                    ops::i32_store(vm, 0, l80, 8u32, l69)?;
                    ops::i32_store(vm, 0, l80, 12u32, l79)?;
                    l81 = l80;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l81);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l62, 24u32)?;
                    l29 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l26, 1i64, host)?;
                    l26 = s_i64_0;
                    break 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l82 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    l85 = l1;
                    l86 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l87 = s_i32_0;
                    vm.memory_copy(0, 0, l87, l85, 44i32, host)?;
                    ops::i64_store(vm, 0, l87, 0u32, l86)?;
                    l88 = l87;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l90 = s_i32_1;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l90, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l90, 24u32, 7309464379114465056i64)?;
                    ops::i32_store8(vm, 0, l90, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l90, 33u32, 105i32)?;
                    ops::i32_store8(vm, 0, l90, 34u32, 110i32)?;
                    ops::i32_store8(vm, 0, l90, 35u32, 103i32)?;
                    ops::i32_store8(vm, 0, l90, 36u32, 32i32)?;
                    ops::i32_store8(vm, 0, l90, 37u32, 105i32)?;
                    ops::i32_store8(vm, 0, l90, 38u32, 110i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 34i32, host)?;
                    l91 = s_i32_2;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l91, 16u32, 8462107708318706028i64)?;
                    ops::i64_store(vm, 0, l91, 24u32, 7237111017487886708i64)?;
                    ops::i32_store8(vm, 0, l91, 32u32, 121i32)?;
                    ops::i32_store8(vm, 0, l91, 33u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l90, l91, host)?;
                    l92 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                    l93 = s_i32_1;
                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                    ops::i32_store(vm, 0, l93, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l93, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l93, 16u32, 102i32)?;
                    ops::i32_store8(vm, 0, l93, 17u32, 111i32)?;
                    ops::i32_store8(vm, 0, l93, 18u32, 114i32)?;
                    ops::i32_store8(vm, 0, l93, 19u32, 32i32)?;
                    ops::i32_store8(vm, 0, l93, 20u32, 39i32)?;
                    l94 = l93;
                    l95 = l3;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                    l96 = s_i32_1;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l96, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l96, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l96, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l96, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l96, 20u32, 32i32)?;
                    l97 = l96;
                    s_i64_1 = ops::i64_load(vm, 0, l62, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l62, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, s_i64_1, s_i64_2, host)?;
                    l98 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                    l99 = s_i32_1;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l99, 16u32, l92)?;
                    ops::i32_store(vm, 0, l99, 20u32, l94)?;
                    ops::i32_store(vm, 0, l99, 24u32, l95)?;
                    ops::i32_store(vm, 0, l99, 28u32, l97)?;
                    ops::i32_store(vm, 0, l99, 32u32, l98)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l89, l99, host)?;
                    l100 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store8(vm, 0, l101, 0u32, l82)?;
                    ops::i32_store(vm, 0, l101, 4u32, l84)?;
                    ops::i32_store(vm, 0, l101, 8u32, l88)?;
                    ops::i32_store(vm, 0, l101, 12u32, l100)?;
                    l102 = l101;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l102);
                } else {
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 40i32, host)?;
            l103 = s_i32_3;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l103, 16u32, 7956009438192627311i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l103, 24u32, 7956018264456437861i64)?;
            ops::i64_store(vm, 0, l103, 32u32, 8243105062447489125i64)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 13usize, l0, l26, s_i32_2, l103, host)?;
            l104 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l105 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                    l107 = l106;
                    l108 = l1;
                    s_i64_0 = ops::i64_load(vm, 0, l104, 32u32)?;
                    l109 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l110 = s_i32_0;
                    vm.memory_copy(0, 0, l110, l108, 44i32, host)?;
                    ops::i64_store(vm, 0, l110, 0u32, l109)?;
                    l111 = l110;
                    s_i32_0 = ops::i32_load(vm, 0, l104, 40u32)?;
                    l112 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l113 = s_i32_0;
                    ops::i32_store8(vm, 0, l113, 0u32, l105)?;
                    ops::i32_store(vm, 0, l113, 4u32, l107)?;
                    ops::i32_store(vm, 0, l113, 8u32, l111)?;
                    ops::i32_store(vm, 0, l113, 12u32, l112)?;
                    l114 = l113;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l114);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l27, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l104, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l27, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l104, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l27, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l28, 1i64, host)?;
            l28 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l104, 32u32)?;
            l26 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_11: {
        if ops::i64_ge_u(l26, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l115 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            l117 = l116;
            l118 = l1;
            l119 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l120 = s_i32_0;
            vm.memory_copy(0, 0, l120, l118, 44i32, host)?;
            ops::i64_store(vm, 0, l120, 0u32, l119)?;
            l121 = l120;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 52i32, host)?;
            l123 = s_i32_1;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l123, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l123, 24u32, 2334393380931266848i64)?;
            ops::i64_store(vm, 0, l123, 32u32, 2334393381065944946i64)?;
            ops::i64_store(vm, 0, l123, 40u32, 7453010382200861811i64)?;
            ops::i32_store8(vm, 0, l123, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l123, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l123, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l123, 51u32, 32i32)?;
            l124 = l123;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l4, l5, host)?;
            l125 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l126 = s_i32_1;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l126, 16u32, l124)?;
            ops::i32_store(vm, 0, l126, 20u32, l125)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l122, l126, host)?;
            l127 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l128 = s_i32_0;
            ops::i32_store8(vm, 0, l128, 0u32, l115)?;
            ops::i32_store(vm, 0, l128, 4u32, l117)?;
            ops::i32_store(vm, 0, l128, 8u32, l121)?;
            ops::i32_store(vm, 0, l128, 12u32, l127)?;
            l129 = l128;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l129);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l26, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l130 = ops::i64_eq(s_i64_0, l29);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l24, host)?;
    l131 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    l132 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l133 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    l134 = s_i32_0;
    l135 = l1;
    l136 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l137 = s_i32_0;
    vm.memory_copy(0, 0, l137, l135, 44i32, host)?;
    ops::i64_store(vm, 0, l137, 0u32, l136)?;
    l138 = l137;
    l139 = l28;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l140 = s_i32_1;
    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
    ops::i32_store(vm, 0, l140, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l140, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l140, 16u32, l139)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l132, l140, host)?;
    l141 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l142 = s_i32_0;
    vm.memory_copy(0, 0, l142, l138, 44i32, host)?;
    ops::i32_store(vm, 0, l142, 12u32, l141)?;
    l143 = l142;
    l144 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
    l145 = s_i32_1;
    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
    ops::i32_store(vm, 0, l145, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l145, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l145, 16u32, l144)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l133, l145, host)?;
    l146 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l147 = s_i32_0;
    vm.memory_copy(0, 0, l147, l143, 44i32, host)?;
    ops::i32_store(vm, 0, l147, 16u32, l146)?;
    l148 = l147;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l149 = s_i32_0;
    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
    ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
    l150 = l149;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l151 = s_i32_0;
    vm.memory_copy(0, 0, l151, l148, 44i32, host)?;
    ops::i32_store(vm, 0, l151, 24u32, l150)?;
    l152 = l151;
    'blk_12: {
        if l130 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 20usize, l0, l152, l29, l9, l12, l4, l5, l131, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 21usize, l0, l152, l29, l9, l11, l12, l4, l5, l131, host)?;
        }
    }
    l153 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l153, 16u32)?;
    l154 = s_i32_0;
    l155 = l132;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l156 = s_i32_0;
    vm.memory_copy(0, 0, l156, l154, 44i32, host)?;
    ops::i32_store(vm, 0, l156, 12u32, l155)?;
    l157 = l156;
    l158 = l133;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l159 = s_i32_0;
    vm.memory_copy(0, 0, l159, l157, 44i32, host)?;
    ops::i32_store(vm, 0, l159, 16u32, l158)?;
    l160 = l159;
    l161 = l134;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l162 = s_i32_0;
    vm.memory_copy(0, 0, l162, l160, 44i32, host)?;
    ops::i32_store(vm, 0, l162, 24u32, l161)?;
    l163 = l162;
    l164 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l165 = s_i32_0;
    vm.memory_copy(0, 0, l165, l163, 44i32, host)?;
    ops::i32_store8(vm, 0, l165, 28u32, l164)?;
    l166 = l165;
    s_i32_0 = ops::i32_load8_u(vm, 0, l153, 0u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l167 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
            ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
            l169 = l168;
            l170 = l166;
            s_i32_0 = ops::i32_load(vm, 0, l153, 20u32)?;
            l171 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l172 = s_i32_0;
            ops::i32_store8(vm, 0, l172, 0u32, l167)?;
            ops::i32_store(vm, 0, l172, 4u32, l169)?;
            ops::i32_store(vm, 0, l172, 8u32, l170)?;
            ops::i32_store(vm, 0, l172, 12u32, l171)?;
            l173 = l172;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l173);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l153, 8u32)?;
    l174 = s_i64_0;
    'blk_14: {
        if l130 != 0 {
            s_i64_0 = l10;
        } else {
            s_i64_0 = l11;
        }
    }
    l175 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l166, 20u32)?;
    l176 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l166, l174, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 23usize, l0, s_i32_1, l174, l175, l6, host)?;
    l177 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l177, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, s_i32_0, l176, host)?;
    l178 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l177, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l179 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l180 = s_i32_0;
            ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
            ops::i32_store(vm, 0, l180, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l180, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
            l181 = l180;
            l182 = l178;
            s_i32_0 = ops::i32_load(vm, 0, l177, 12u32)?;
            l183 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l184 = s_i32_0;
            ops::i32_store8(vm, 0, l184, 0u32, l179)?;
            ops::i32_store(vm, 0, l184, 4u32, l181)?;
            ops::i32_store(vm, 0, l184, 8u32, l182)?;
            ops::i32_store(vm, 0, l184, 12u32, l183)?;
            l185 = l184;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l185);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l177, 4u32)?;
    l186 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
    l187 = s_i32_0;
    ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
    ops::i32_store(vm, 0, l187, 4u32, 19i32)?;
    ops::i32_store(vm, 0, l187, 8u32, 19i32)?;
    ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l187, 16u32, 8223684444468047433i64)?;
    ops::i64_store(vm, 0, l187, 24u32, 7142820533899654511i64)?;
    ops::i32_store8(vm, 0, l187, 32u32, 97i32)?;
    ops::i32_store8(vm, 0, l187, 33u32, 108i32)?;
    ops::i32_store8(vm, 0, l187, 34u32, 108i32)?;
    s_i32_4 = ops::i32_load(vm, 0, l186, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 25usize, l187, l4, l5, l28, ops::i64_extend_i32_u(s_i32_4), host)?;
    l188 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l188, 4u32)?;
    'blk_16: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l189 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l190 = s_i32_0;
            ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
            ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
            l191 = l190;
            l192 = l178;
            l193 = l188;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l194 = s_i32_0;
            ops::i32_store8(vm, 0, l194, 0u32, l189)?;
            ops::i32_store(vm, 0, l194, 4u32, l191)?;
            ops::i32_store(vm, 0, l194, 8u32, l192)?;
            ops::i32_store(vm, 0, l194, 12u32, l193)?;
            l195 = l194;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l195);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l27, host)?;
    l196 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
    l197 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l196, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l197, 4u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l186, 4u32)?;
    s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 27usize, ops::i64_extend_i32_u(s_i32_3), 4i64, host)?;
    s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_3, 6i64, host)?;
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_2), s_i64_3, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_1), s_i64_2, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
    l198 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    vm.deduct_1(host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l198, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l198, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l198, l24, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l198, l196, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l198, l197, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l198, s_i32_1, host)?;
    l199 = l186;
    s_i32_0 = ops::i32_load(vm, 0, l199, 0u32)?;
    l200 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l199, 4u32)?;
    l201 = s_i32_0;
    l202 = 0i32;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l202, l201) != 0 {
                break 'blk_17;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l200, ops::i32_mul(l202, 4i32)), 0u32)?;
            l203 = s_i32_0;
            'blk_19: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l198, l203, host)?;
            }
            l202 = ops::i32_add(l202, 1i32);
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l198, s_i32_1, host)?;
    l204 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l198, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 28usize, s_i32_0, l25, host)?;
    l205 = s_i32_0;
    l206 = l178;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l207 = s_i32_0;
    ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
    ops::i32_store(vm, 0, l207, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l207, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
    l208 = l207;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l209 = s_i32_0;
    ops::i32_store8(vm, 0, l209, 0u32, l204)?;
    ops::i32_store(vm, 0, l209, 4u32, l205)?;
    ops::i32_store(vm, 0, l209, 8u32, l206)?;
    ops::i32_store(vm, 0, l209, 12u32, l208)?;
    l210 = l209;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l210);
    }

    #[inline(never)]
    pub fn f_dae82a84cd8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i64, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
    let mut l7: i32 = p7;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l10)?;
            ops::i32_store(vm, 0, l15, 4u32, l12)?;
            ops::i32_store(vm, 0, l15, 8u32, l13)?;
            ops::i32_store(vm, 0, l15, 12u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, l1, l2, l5, l7, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l19)?;
            ops::i32_store(vm, 0, l24, 4u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l22)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l8)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            'blk_4: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
                    l34 = s_i32_1;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 29i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 29i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 7956017139123711557i64)?;
                    ops::i64_store(vm, 0, l34, 24u32, 7956018264456441191i64)?;
                    ops::i64_store(vm, 0, l34, 32u32, 7310016635638784101i64)?;
                    ops::i32_store8(vm, 0, l34, 40u32, 110i32)?;
                    ops::i32_store8(vm, 0, l34, 41u32, 99i32)?;
                    ops::i32_store8(vm, 0, l34, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l34, 43u32, 32i32)?;
                    ops::i32_store8(vm, 0, l34, 44u32, 39i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l34, l3, host)?;
                    l35 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l36 = s_i32_1;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l36, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l36, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l36, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l36, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l36, 20u32, 32i32)?;
                    vm.deduct_1(host)?;
                    l37 = l36;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l5, l6, host)?;
                    l38 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l39 = s_i32_1;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l39, 16u32, 8749489599638890784i64)?;
                    ops::i64_store(vm, 0, l39, 24u32, 7234319696884687136i64)?;
                    ops::i64_store(vm, 0, l39, 32u32, 2334382385932429600i64)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
                    l40 = s_i32_2;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 7956018264456437857i64)?;
                    ops::i32_store8(vm, 0, l40, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l40, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l40, 26u32, 98i32)?;
                    ops::i32_store8(vm, 0, l40, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l40, 28u32, 100i32)?;
                    ops::i32_store8(vm, 0, l40, 29u32, 121i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l39, l40, host)?;
                    l41 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l42 = s_i32_1;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l42, 16u32, l35)?;
                    ops::i32_store(vm, 0, l42, 20u32, l37)?;
                    ops::i32_store(vm, 0, l42, 24u32, l38)?;
                    ops::i32_store(vm, 0, l42, 28u32, l41)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l33, l42, host)?;
                    l43 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store8(vm, 0, l44, 0u32, l29)?;
                    ops::i32_store(vm, 0, l44, 4u32, l31)?;
                    ops::i32_store(vm, 0, l44, 8u32, l32)?;
                    ops::i32_store(vm, 0, l44, 12u32, l43)?;
                    l45 = l44;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l45);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
            l46 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l48 = s_i32_1;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l48, 16u32, 2334393381065944914i64)?;
            ops::i32_store8(vm, 0, l48, 24u32, 39i32)?;
            l49 = l48;
            l50 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l51 = s_i32_1;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l51, 16u32, 39i32)?;
            l52 = l51;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l53 = s_i32_1;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l53, 16u32, l49)?;
            ops::i32_store(vm, 0, l53, 20u32, l50)?;
            ops::i32_store(vm, 0, l53, 24u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l47, l53, host)?;
            s_i64_3 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l27, l46, host)?;
            s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l28, l46, host)?;
            s_i32_5 = ops::i32_load(vm, 0, l26, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i64_ret_i32(vm, c_map, 11usize, s_i32_0, l5, l6, s_i64_3, s_i32_4, ops::i64_extend_i32_u(s_i32_5), host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
            vm.deduct_1(host)?;
            'blk_5: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l55 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    l58 = s_i32_0;
                    l59 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store8(vm, 0, l60, 0u32, l55)?;
                    ops::i32_store(vm, 0, l60, 4u32, l57)?;
                    ops::i32_store(vm, 0, l60, 8u32, l58)?;
                    ops::i32_store(vm, 0, l60, 12u32, l59)?;
                    l61 = l60;
                    vm.set_mapped_i32(g_map, 0usize, l8)?;
                    return Ok(l61);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, s_i64_0, 4i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, s_i64_0, host)?;
    l62 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l62, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l62, s_i32_1, host)?;
    l63 = l26;
    s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    l65 = s_i32_0;
    l66 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l66, l65) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
            l67 = s_i32_0;
            'blk_8: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l62, l67, host)?;
            }
            l66 = ops::i32_add(l66, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l62, s_i32_1, host)?;
    l68 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l62, host)?;
    l69 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    l72 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i32_store8(vm, 0, l73, 0u32, l68)?;
    ops::i32_store(vm, 0, l73, 4u32, l69)?;
    ops::i32_store(vm, 0, l73, 8u32, l70)?;
    ops::i32_store(vm, 0, l73, 12u32, l72)?;
    l74 = l73;
    vm.set_mapped_i32(g_map, 0usize, l8)?;
    return Ok(l74);
    }

    #[inline(never)]
    pub fn f_ca267127283e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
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
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l3, l4, l5, 1i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 1u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    l12 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l9)?;
                    ops::i32_store(vm, 0, l14, 4u32, l11)?;
                    ops::i32_store(vm, 0, l14, 8u32, l12)?;
                    ops::i32_store(vm, 0, l14, 12u32, l13)?;
                    l15 = l14;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
                } else {
                }
            }
            l16 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l17 = s_i32_0;
            l18 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l16)?;
            ops::i32_store(vm, 0, l21, 4u32, l17)?;
            ops::i32_store(vm, 0, l21, 8u32, l18)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, l5, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 1u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l24 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    l26 = l25;
                    l27 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                    l28 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l24)?;
                    ops::i32_store(vm, 0, l29, 4u32, l26)?;
                    ops::i32_store(vm, 0, l29, 8u32, l27)?;
                    ops::i32_store(vm, 0, l29, 12u32, l28)?;
                    l30 = l29;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
                } else {
                }
            }
            l31 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l32 = s_i32_0;
            l33 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l31)?;
            ops::i32_store(vm, 0, l36, 4u32, l32)?;
            ops::i32_store(vm, 0, l36, 8u32, l33)?;
            ops::i32_store(vm, 0, l36, 12u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l37));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 4usize, l3, s_i32_1, l4, l5, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 1u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    l42 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                    l43 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store8(vm, 0, l44, 0u32, l39)?;
                    ops::i32_store(vm, 0, l44, 4u32, l41)?;
                    ops::i32_store(vm, 0, l44, 8u32, l42)?;
                    ops::i32_store(vm, 0, l44, 12u32, l43)?;
                    l45 = l44;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l45));
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_2;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l47 = s_i32_3;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l47, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l47, 24u32, 7596482355991768096i64)?;
            ops::i64_store(vm, 0, l47, 32u32, 8391086180584809844i64)?;
            ops::i64_store(vm, 0, l47, 40u32, 6998707544847053409i64)?;
            ops::i32_store8(vm, 0, l47, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l47, 49u32, 32i32)?;
            l48 = l47;
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
            l49 = s_i32_3;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l50 = s_i32_3;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l50, 16u32, l48)?;
            ops::i32_store(vm, 0, l50, 20u32, l49)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l46, l50, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l1, s_i32_2, l6, host)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l52 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    l54 = l53;
                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                    l55 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l51, 12u32)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store8(vm, 0, l57, 0u32, l52)?;
                    ops::i32_store(vm, 0, l57, 4u32, l54)?;
                    ops::i32_store(vm, 0, l57, 8u32, l55)?;
                    ops::i32_store(vm, 0, l57, 12u32, l56)?;
                    l58 = l57;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l58));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, s_i64_0, 6i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_0, host)?;
            l60 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l60, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l60, s_i32_1, host)?;
            l61 = l59;
            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
            l63 = s_i32_0;
            l64 = 0i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l64, l63) != 0 {
                        break 'blk_8;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l62, ops::i32_mul(l64, 4i32)), 0u32)?;
                    l65 = s_i32_0;
                    'blk_10: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l60, l65, host)?;
                    }
                    l64 = ops::i32_add(l64, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l60, s_i32_1, host)?;
            l66 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l60, host)?;
            l67 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            l70 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store8(vm, 0, l71, 0u32, l66)?;
            ops::i32_store(vm, 0, l71, 4u32, l67)?;
            ops::i32_store(vm, 0, l71, 8u32, l68)?;
            ops::i32_store(vm, 0, l71, 12u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l72));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l3, 1i32, host)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l74 = l0;
            l75 = l1;
            l76 = l4;
            l77 = l5;
            l78 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t0 = l74;
            let __t1 = l75;
            let __t2 = l76;
            let __t3 = l77;
            let __t4 = l78;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l79 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
    ops::i32_store(vm, 0, l79, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l79, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l79, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l79, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l3, l79, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l80 = l0;
            l81 = l1;
            l82 = l2;
            l83 = l3;
            l84 = l4;
            l85 = l5;
            l86 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t5 = l80;
            let __t6 = l81;
            let __t7 = l82;
            let __t8 = l83;
            let __t9 = l84;
            let __t10 = l85;
            let __t11 = l86;
            return dispatch.tail_step_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(c_map, 17usize, __t5, __t6, __t7, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l3, 47i32, host)?;
    l87 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l87, 0u32)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l88 = s_i32_1;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l88, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l88, 17u32, 99i32)?;
            ops::i32_store8(vm, 0, l88, 18u32, 47i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l3, l88, host)?;
            l89 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l89, 0u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
                    l90 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l90, 47i32, host)?;
                    l91 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l90, host)?;
                            l92 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l93 = l0;
                                    l94 = l1;
                                    l95 = l2;
                                    l96 = l3;
                                    l97 = l90;
                                    l98 = l4;
                                    l99 = l5;
                                    l100 = l6;
                                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                                    let __t12 = l93;
                                    let __t13 = l94;
                                    let __t14 = l95;
                                    let __t15 = l96;
                                    let __t16 = l97;
                                    let __t17 = l98;
                                    let __t18 = l99;
                                    let __t19 = l100;
                                    return dispatch.tail_step_p_i32_i32_i64_i32_i32_i64_i64_i32_ret_i32(c_map, 21usize, __t12, __t13, __t14, __t15, __t16, __t17, __t18, __t19);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 32u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_ret_i32(vm, c_map, 22usize, l3, s_i32_1, l4, l5, host)?;
            l101 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l101, 0u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l102 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    l104 = l103;
                    l105 = l1;
                    s_i32_0 = ops::i32_load(vm, 0, l101, 8u32)?;
                    l106 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l107 = s_i32_0;
                    ops::i32_store8(vm, 0, l107, 0u32, l102)?;
                    ops::i32_store(vm, 0, l107, 4u32, l104)?;
                    ops::i32_store(vm, 0, l107, 8u32, l105)?;
                    ops::i32_store(vm, 0, l107, 12u32, l106)?;
                    l108 = l107;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l108));
                } else {
                }
            }
            l109 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
            l110 = s_i32_0;
            l111 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l112 = s_i32_0;
            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
            l113 = l112;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store8(vm, 0, l114, 0u32, l109)?;
            ops::i32_store(vm, 0, l114, 4u32, l110)?;
            ops::i32_store(vm, 0, l114, 8u32, l111)?;
            ops::i32_store(vm, 0, l114, 12u32, l113)?;
            l115 = l114;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l115));
        } else {
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l116 = s_i32_3;
    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
    ops::i32_store(vm, 0, l116, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l116, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l116, 16u32, 2334393381065944946i64)?;
    ops::i32_store8(vm, 0, l116, 24u32, 99i32)?;
    ops::i32_store8(vm, 0, l116, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l116, 26u32, 108i32)?;
    ops::i32_store8(vm, 0, l116, 27u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 23usize, l3, l4, l5, l116, host)?;
    l117 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
    'blk_18: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l118 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            l120 = l119;
            l121 = l1;
            l122 = l117;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l123 = s_i32_0;
            ops::i32_store8(vm, 0, l123, 0u32, l118)?;
            ops::i32_store(vm, 0, l123, 4u32, l120)?;
            ops::i32_store(vm, 0, l123, 8u32, l121)?;
            ops::i32_store(vm, 0, l123, 12u32, l122)?;
            l124 = l123;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l124));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 24usize, s_i32_0, l3, host)?;
    l125 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l125, 0u32)?;
    'blk_19: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l126 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            l128 = l127;
            l129 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l131 = s_i32_1;
            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
            ops::i32_store(vm, 0, l131, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l131, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l131, 16u32, 2336936577129475669i64)?;
            ops::i64_store(vm, 0, l131, 24u32, 2334393381065944946i64)?;
            ops::i32_store8(vm, 0, l131, 32u32, 39i32)?;
            l132 = l131;
            l133 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l134 = s_i32_1;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l134, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l134, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l134, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l134, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l134, 20u32, 32i32)?;
            l135 = l134;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l4, l5, host)?;
            l136 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l137 = s_i32_1;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l137, 16u32, l132)?;
            ops::i32_store(vm, 0, l137, 20u32, l133)?;
            ops::i32_store(vm, 0, l137, 24u32, l135)?;
            ops::i32_store(vm, 0, l137, 28u32, l136)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l130, l137, host)?;
            l138 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l139 = s_i32_0;
            ops::i32_store8(vm, 0, l139, 0u32, l126)?;
            ops::i32_store(vm, 0, l139, 4u32, l128)?;
            ops::i32_store(vm, 0, l139, 8u32, l129)?;
            ops::i32_store(vm, 0, l139, 12u32, l138)?;
            l140 = l139;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l140));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 25usize, l0, l1, l2, l4, l6, host)?;
    l141 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l142 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l143 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
            ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
            l144 = l143;
            s_i32_0 = ops::i32_load(vm, 0, l141, 8u32)?;
            l145 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l141, 12u32)?;
            l146 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l147 = s_i32_0;
            ops::i32_store8(vm, 0, l147, 0u32, l142)?;
            ops::i32_store(vm, 0, l147, 4u32, l144)?;
            ops::i32_store(vm, 0, l147, 8u32, l145)?;
            ops::i32_store(vm, 0, l147, 12u32, l146)?;
            l148 = l147;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l148));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
    l149 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l125, 17u32)?;
    vm.deduct_1(host)?;
    'blk_21: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l150 = s_i32_0;
            ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
            ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l151 = s_i32_1;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l151, 16u32, 2334393381065944914i64)?;
            ops::i32_store8(vm, 0, l151, 24u32, 39i32)?;
            l152 = l151;
            l153 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l154 = s_i32_1;
            ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
            ops::i32_store(vm, 0, l154, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l154, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l154, 16u32, 39i32)?;
            l155 = l154;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l156 = s_i32_1;
            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
            ops::i32_store(vm, 0, l156, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l156, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l156, 16u32, l152)?;
            ops::i32_store(vm, 0, l156, 20u32, l153)?;
            ops::i32_store(vm, 0, l156, 24u32, l155)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l150, l156, host)?;
            s_i64_3 = ops::i64_load(vm, 0, l125, 8u32)?;
            s_i32_4 = ops::i32_load8_u(vm, 0, l125, 16u32)?;
            s_i32_5 = ops::i32_load(vm, 0, l149, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i64_ret_i32(vm, c_map, 26usize, s_i32_0, l4, l5, s_i64_3, s_i32_4, ops::i64_extend_i32_u(s_i32_5), host)?;
            l157 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l157, 4u32)?;
            'blk_22: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l158 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l159 = s_i32_0;
                    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                    ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                    l160 = l159;
                    s_i32_0 = ops::i32_load(vm, 0, l141, 8u32)?;
                    l161 = s_i32_0;
                    l162 = l157;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l163 = s_i32_0;
                    ops::i32_store8(vm, 0, l163, 0u32, l158)?;
                    ops::i32_store(vm, 0, l163, 4u32, l160)?;
                    ops::i32_store(vm, 0, l163, 8u32, l161)?;
                    ops::i32_store(vm, 0, l163, 12u32, l162)?;
                    l164 = l163;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l164));
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l149, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_0), 4i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, s_i64_0, 4i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_0, host)?;
    l165 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l165, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l165, s_i32_1, host)?;
    l166 = l149;
    s_i32_0 = ops::i32_load(vm, 0, l166, 0u32)?;
    l167 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l166, 4u32)?;
    l168 = s_i32_0;
    l169 = 0i32;
    'blk_23: {
        'blk_24: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l169, l168) != 0 {
                break 'blk_23;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l167, ops::i32_mul(l169, 4i32)), 0u32)?;
            l170 = s_i32_0;
            'blk_25: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l165, l170, host)?;
            }
            l169 = ops::i32_add(l169, 1i32);
            continue 'blk_24;
            break 'blk_24;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l165, s_i32_1, host)?;
    l171 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l165, host)?;
    l172 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l141, 8u32)?;
    l173 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l174 = s_i32_0;
    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
    ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
    l175 = l174;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l176 = s_i32_0;
    ops::i32_store8(vm, 0, l176, 0u32, l171)?;
    ops::i32_store(vm, 0, l176, 4u32, l172)?;
    ops::i32_store(vm, 0, l176, 8u32, l173)?;
    ops::i32_store(vm, 0, l176, 12u32, l175)?;
    l177 = l176;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l177));
    }

    #[inline(never)]
    pub fn f_ca267127283e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ca267127283e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6580dbdc6c06_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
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
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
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
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i64 = 0i64;
    let mut l197: i64 = 0i64;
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
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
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
    let mut l310: i64 = 0i64;
    let mut l311: i32 = 0i32;
    let mut l312: i64 = 0i64;
    let mut l313: i64 = 0i64;
    let mut l314: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 8028075772644520015i64)?;
            ops::i32_store8(vm, 0, l13, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l13, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l13, 26u32, 39i32)?;
            l14 = l13;
            l15 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l16, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l16, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l16, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l16, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l16, 20u32, 32i32)?;
            l17 = l16;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            l18 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 7093854847483734304i64)?;
            ops::i64_store(vm, 0, l19, 24u32, 7955925875246261353i64)?;
            ops::i64_store(vm, 0, l19, 32u32, 2329035451995018016i64)?;
            ops::i32_store8(vm, 0, l19, 40u32, 51i32)?;
            ops::i32_store8(vm, 0, l19, 41u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
            l20 = s_i32_2;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 7142828174830695464i64)?;
            ops::i64_store(vm, 0, l20, 24u32, 8295740900372604264i64)?;
            ops::i64_store(vm, 0, l20, 32u32, 8314605285845069157i64)?;
            ops::i64_store(vm, 0, l20, 40u32, 7310021098310300192i64)?;
            ops::i32_store8(vm, 0, l20, 48u32, 100i32)?;
            ops::i32_store8(vm, 0, l20, 49u32, 41i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l19, l20, host)?;
            l21 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l22 = s_i32_1;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l22, 16u32, l14)?;
            ops::i32_store(vm, 0, l22, 20u32, l15)?;
            ops::i32_store(vm, 0, l22, 24u32, l17)?;
            ops::i32_store(vm, 0, l22, 28u32, l18)?;
            ops::i32_store(vm, 0, l22, 32u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l8)?;
            ops::i32_store(vm, 0, l24, 4u32, l10)?;
            ops::i32_store(vm, 0, l24, 8u32, l11)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l26 = s_i32_1;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l26, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l26, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l26, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l26, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l26, 19u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l26, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l27 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 1i32, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l29, 16u32, l28)?;
            l30 = l29;
            l31 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l27)?;
            ops::i32_store(vm, 0, l34, 4u32, l30)?;
            ops::i32_store(vm, 0, l34, 8u32, l31)?;
            ops::i32_store(vm, 0, l34, 12u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l36 = s_i32_1;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l36, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l36, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l36, 18u32, 108i32)?;
    ops::i32_store8(vm, 0, l36, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l36, 20u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l36, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l37 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 0i32, host)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l39, 16u32, l38)?;
            l40 = l39;
            l41 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l37)?;
            ops::i32_store(vm, 0, l44, 4u32, l40)?;
            ops::i32_store(vm, 0, l44, 8u32, l41)?;
            ops::i32_store(vm, 0, l44, 12u32, l43)?;
            l45 = l44;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l45));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l46 = s_i32_1;
    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
    ops::i32_store(vm, 0, l46, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l46, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l46, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l46, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l46, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l46, 19u32, 97i32)?;
    ops::i32_store8(vm, 0, l46, 20u32, 107i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l46, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l47 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l49, 16u32, l48)?;
            vm.deduct_1(host)?;
            l50 = l49;
            l51 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store8(vm, 0, l54, 0u32, l47)?;
            ops::i32_store(vm, 0, l54, 4u32, l50)?;
            ops::i32_store(vm, 0, l54, 8u32, l51)?;
            ops::i32_store(vm, 0, l54, 12u32, l53)?;
            l55 = l54;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l56 = s_i32_1;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l56, 16u32, 7310870969309884259i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l56, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l57 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 16u32, l58)?;
            l60 = l59;
            l61 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store8(vm, 0, l64, 0u32, l57)?;
            ops::i32_store(vm, 0, l64, 4u32, l60)?;
            ops::i32_store(vm, 0, l64, 8u32, l61)?;
            ops::i32_store(vm, 0, l64, 12u32, l63)?;
            l65 = l64;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l66 = s_i32_1;
    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
    ops::i32_store(vm, 0, l66, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l66, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l66, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l66, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l66, 18u32, 112i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l66, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l67 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 16u32, l68)?;
            l70 = l69;
            l71 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store8(vm, 0, l74, 0u32, l67)?;
            ops::i32_store(vm, 0, l74, 4u32, l70)?;
            ops::i32_store(vm, 0, l74, 8u32, l71)?;
            ops::i32_store(vm, 0, l74, 12u32, l73)?;
            l75 = l74;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l75));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l76 = s_i32_1;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l76, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l76, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l76, 18u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l76, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l77 = s_i32_1;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l77, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l77, 17u32, 116i32)?;
            ops::i32_store8(vm, 0, l77, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l77, 19u32, 117i32)?;
            ops::i32_store8(vm, 0, l77, 20u32, 99i32)?;
            ops::i32_store8(vm, 0, l77, 21u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l77, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
                    l78 = s_i32_1;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l78, 16u32, 98i32)?;
                    ops::i32_store8(vm, 0, l78, 17u32, 114i32)?;
                    ops::i32_store8(vm, 0, l78, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l78, 19u32, 110i32)?;
                    ops::i32_store8(vm, 0, l78, 20u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l78, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l79 = s_i32_1;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l79, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l79, 17u32, 121i32)?;
                            ops::i32_store8(vm, 0, l79, 18u32, 112i32)?;
                            ops::i32_store8(vm, 0, l79, 19u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l79, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                    l80 = s_i32_1;
                                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                    ops::i32_store(vm, 0, l80, 4u32, 4i32)?;
                                    ops::i32_store(vm, 0, l80, 8u32, 4i32)?;
                                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l80, 16u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l80, 17u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l80, 18u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l80, 19u32, 109i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l80, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            l83 = l82;
            l84 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l86 = s_i32_1;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l86, 16u32, 39i32)?;
            l87 = l86;
            l88 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l89 = s_i32_1;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l89, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l89, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l89, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l89, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l89, 20u32, 32i32)?;
            l90 = l89;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            l91 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l92 = s_i32_1;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l92, 16u32, 8749489599638890784i64)?;
            ops::i64_store(vm, 0, l92, 24u32, 7234319696884687136i64)?;
            ops::i64_store(vm, 0, l92, 32u32, 8459008514595250464i64)?;
            ops::i64_store(vm, 0, l92, 40u32, 7791350979342919020i64)?;
            ops::i32_store8(vm, 0, l92, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l92, 49u32, 118i32)?;
            ops::i32_store8(vm, 0, l92, 50u32, 101i32)?;
            ops::i32_store8(vm, 0, l92, 51u32, 108i32)?;
            l93 = l92;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l94 = s_i32_1;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l94, 16u32, l87)?;
            ops::i32_store(vm, 0, l94, 20u32, l88)?;
            ops::i32_store(vm, 0, l94, 24u32, l90)?;
            ops::i32_store(vm, 0, l94, 28u32, l91)?;
            ops::i32_store(vm, 0, l94, 32u32, l93)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l85, l94, host)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l81)?;
            ops::i32_store(vm, 0, l96, 4u32, l83)?;
            ops::i32_store(vm, 0, l96, 8u32, l84)?;
            ops::i32_store(vm, 0, l96, 12u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l97));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l98 = s_i32_1;
    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
    ops::i32_store(vm, 0, l98, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l98, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l98, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l98, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l98, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l98, 19u32, 102i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l98, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l99, 16u32, 101i32)?;
            ops::i32_store8(vm, 0, l99, 17u32, 108i32)?;
            ops::i32_store8(vm, 0, l99, 18u32, 115i32)?;
            ops::i32_store8(vm, 0, l99, 19u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l99, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l100 = s_i32_1;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l100, 16u32, 99i32)?;
                    ops::i32_store8(vm, 0, l100, 17u32, 97i32)?;
                    ops::i32_store8(vm, 0, l100, 18u32, 115i32)?;
                    ops::i32_store8(vm, 0, l100, 19u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l100, host)?;
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l101 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
            l103 = l102;
            l104 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l106 = s_i32_1;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l106, 16u32, 8386658464824651349i64)?;
            ops::i32_store8(vm, 0, l106, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l106, 25u32, 100i32)?;
            ops::i32_store8(vm, 0, l106, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l106, 27u32, 39i32)?;
            l107 = l106;
            l108 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
            l109 = s_i32_1;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 29i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 29i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l109, 16u32, 7235441220371030055i64)?;
            ops::i64_store(vm, 0, l109, 24u32, 8007443458269061221i64)?;
            ops::i64_store(vm, 0, l109, 32u32, 7521983764430790770i64)?;
            ops::i32_store8(vm, 0, l109, 40u32, 39i32)?;
            ops::i32_store8(vm, 0, l109, 41u32, 32i32)?;
            ops::i32_store8(vm, 0, l109, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l109, 43u32, 116i32)?;
            ops::i32_store8(vm, 0, l109, 44u32, 32i32)?;
            l110 = l109;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            l111 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l112 = s_i32_1;
            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
            ops::i32_store(vm, 0, l112, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l112, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l112, 16u32, l107)?;
            ops::i32_store(vm, 0, l112, 20u32, l108)?;
            ops::i32_store(vm, 0, l112, 24u32, l110)?;
            ops::i32_store(vm, 0, l112, 28u32, l111)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l105, l112, host)?;
            l113 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store8(vm, 0, l114, 0u32, l101)?;
            ops::i32_store(vm, 0, l114, 4u32, l103)?;
            ops::i32_store(vm, 0, l114, 8u32, l104)?;
            ops::i32_store(vm, 0, l114, 12u32, l113)?;
            l115 = l114;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            vm.deduct_1(host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l115));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l116 = s_i32_1;
    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
    ops::i32_store(vm, 0, l116, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l116, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l116, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l116, 17u32, 115i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l116, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l117 = s_i32_1;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l117, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l117, 17u32, 115i32)?;
            ops::i32_store8(vm, 0, l117, 18u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l117, host)?;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l118 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            l120 = l119;
            l121 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l123 = s_i32_1;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l123, 16u32, 39i32)?;
            l124 = l123;
            l125 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l126 = s_i32_1;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l126, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l126, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l126, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l126, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l126, 20u32, 32i32)?;
            l127 = l126;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l4, l5, host)?;
            l128 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l129 = s_i32_1;
            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
            ops::i32_store(vm, 0, l129, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l129, 8u32, 33i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l129, 16u32, 8749489599638890784i64)?;
            ops::i64_store(vm, 0, l129, 24u32, 7234319696884687136i64)?;
            ops::i64_store(vm, 0, l129, 32u32, 8459008514595250464i64)?;
            ops::i64_store(vm, 0, l129, 40u32, 7306071583668331884i64)?;
            ops::i32_store8(vm, 0, l129, 48u32, 114i32)?;
            l130 = l129;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l131 = s_i32_1;
            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
            ops::i32_store(vm, 0, l131, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l131, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l131, 16u32, l124)?;
            ops::i32_store(vm, 0, l131, 20u32, l125)?;
            ops::i32_store(vm, 0, l131, 24u32, l127)?;
            ops::i32_store(vm, 0, l131, 28u32, l128)?;
            ops::i32_store(vm, 0, l131, 32u32, l130)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l122, l131, host)?;
            l132 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l133 = s_i32_0;
            ops::i32_store8(vm, 0, l133, 0u32, l118)?;
            ops::i32_store(vm, 0, l133, 4u32, l120)?;
            ops::i32_store(vm, 0, l133, 8u32, l121)?;
            ops::i32_store(vm, 0, l133, 12u32, l132)?;
            l134 = l133;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l134));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l135 = s_i32_1;
    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
    ops::i32_store(vm, 0, l135, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l135, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l135, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l135, 17u32, 102i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l135, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l136 = l0;
            l137 = l1;
            l138 = l2;
            l139 = l4;
            l140 = l5;
            l141 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t0 = l136;
            let __t1 = l137;
            let __t2 = l138;
            let __t3 = l139;
            let __t4 = l140;
            let __t5 = l141;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3, __t4, __t5);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l142 = s_i32_1;
    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
    ops::i32_store(vm, 0, l142, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l142, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l142, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l142, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l142, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l142, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l142, 20u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l142, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l143 = l0;
            l144 = l1;
            l145 = l2;
            l146 = l4;
            l147 = l5;
            l148 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t6 = l143;
            let __t7 = l144;
            let __t8 = l145;
            let __t9 = l146;
            let __t10 = l147;
            let __t11 = l148;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_ret_i32(c_map, 9usize, __t6, __t7, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
    l149 = s_i32_1;
    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
    ops::i32_store(vm, 0, l149, 4u32, 7i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l149, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l149, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l149, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l149, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l149, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l149, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l149, 21u32, 99i32)?;
    ops::i32_store8(vm, 0, l149, 22u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l149, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l150 = l0;
            l151 = l1;
            l152 = l2;
            l153 = l4;
            l154 = l5;
            l155 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t12 = l150;
            let __t13 = l151;
            let __t14 = l152;
            let __t15 = l153;
            let __t16 = l154;
            let __t17 = l155;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_ret_i32(c_map, 10usize, __t12, __t13, __t14, __t15, __t16, __t17);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l156 = s_i32_1;
    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
    ops::i32_store(vm, 0, l156, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l156, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l156, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l156, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l156, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l156, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l156, 20u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l156, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            l157 = l0;
            l158 = l1;
            l159 = l2;
            l160 = l4;
            l161 = l5;
            l162 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t18 = l157;
            let __t19 = l158;
            let __t20 = l159;
            let __t21 = l160;
            let __t22 = l161;
            let __t23 = l162;
            return dispatch.tail_step_p_i32_i32_i64_i64_i64_i32_ret_i32(c_map, 11usize, __t18, __t19, __t20, __t21, __t22, __t23);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 12usize, l0, l1, l2, l3, l4, l5, l6, host)?;
    l163 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l163, 0u32)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l163, 1u32)?;
            l164 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l163, 4u32)?;
            l165 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l163, 8u32)?;
            l166 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l163, 12u32)?;
            l167 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l168 = s_i32_0;
            ops::i32_store8(vm, 0, l168, 0u32, l164)?;
            ops::i32_store(vm, 0, l168, 4u32, l165)?;
            ops::i32_store(vm, 0, l168, 8u32, l166)?;
            ops::i32_store(vm, 0, l168, 12u32, l167)?;
            l169 = l168;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l169));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l170 = s_i32_1;
    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
    ops::i32_store(vm, 0, l170, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l170, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l170, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l170, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l170, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l170, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l170, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l170, 21u32, 119i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l170, host)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l171 = s_i32_1;
            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
            ops::i32_store(vm, 0, l171, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l171, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l171, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l171, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l171, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l171, 19u32, 118i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l171, host)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l172 = s_i32_1;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l172, 16u32, 119i32)?;
                    ops::i32_store8(vm, 0, l172, 17u32, 114i32)?;
                    ops::i32_store8(vm, 0, l172, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l172, 19u32, 112i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l172, host)?;
                    vm.deduct_1(host)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
                            l173 = s_i32_1;
                            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                            ops::i32_store(vm, 0, l173, 4u32, 6i32)?;
                            ops::i32_store(vm, 0, l173, 8u32, 6i32)?;
                            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l173, 16u32, 117i32)?;
                            ops::i32_store8(vm, 0, l173, 17u32, 110i32)?;
                            ops::i32_store8(vm, 0, l173, 18u32, 119i32)?;
                            ops::i32_store8(vm, 0, l173, 19u32, 114i32)?;
                            ops::i32_store8(vm, 0, l173, 20u32, 97i32)?;
                            ops::i32_store8(vm, 0, l173, 21u32, 112i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l173, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_25: {
        if s_i32_0 != 0 {
            l174 = l0;
            l175 = l1;
            l176 = l2;
            l177 = l3;
            l178 = l4;
            l179 = l5;
            l180 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t24 = l174;
            let __t25 = l175;
            let __t26 = l176;
            let __t27 = l177;
            let __t28 = l178;
            let __t29 = l179;
            let __t30 = l180;
            return dispatch.tail_step_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(c_map, 13usize, __t24, __t25, __t26, __t27, __t28, __t29, __t30);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
    l181 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
    ops::i32_store(vm, 0, l181, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l181, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l181, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l181, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l181, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l181, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l181, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l181, 21u32, 119i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l181, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l182 = s_i32_1;
            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
            ops::i32_store(vm, 0, l182, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l182, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l182, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l182, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l182, 18u32, 112i32)?;
            ops::i32_store8(vm, 0, l182, 19u32, 78i32)?;
            ops::i32_store8(vm, 0, l182, 20u32, 101i32)?;
            ops::i32_store8(vm, 0, l182, 21u32, 119i32)?;
            ops::i32_store8(vm, 0, l182, 22u32, 58i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l182, host)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                    l183 = s_i32_1;
                    ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
                    ops::i32_store(vm, 0, l183, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l183, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l183, 16u32, 7299900016535172211i64)?;
                    ops::i32_store8(vm, 0, l183, 24u32, 119i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l183, host)?;
                }
            }
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            l184 = l0;
            l185 = l1;
            l186 = l3;
            l187 = l4;
            l188 = l5;
            l189 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t31 = l184;
            let __t32 = l185;
            let __t33 = l186;
            let __t34 = l187;
            let __t35 = l188;
            let __t36 = l189;
            return dispatch.tail_step_p_i32_i32_i32_i64_i64_i32_ret_i32(c_map, 14usize, __t31, __t32, __t33, __t34, __t35, __t36);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l190 = s_i32_1;
    ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
    ops::i32_store(vm, 0, l190, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l190, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l190, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l190, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l190, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l190, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l190, 20u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l190, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l191 = s_i32_1;
            ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
            ops::i32_store(vm, 0, l191, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l191, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l191, 16u32, 119i32)?;
            ops::i32_store8(vm, 0, l191, 17u32, 105i32)?;
            ops::i32_store8(vm, 0, l191, 18u32, 116i32)?;
            ops::i32_store8(vm, 0, l191, 19u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l191, host)?;
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l192 = l0;
            l193 = l1;
            l194 = l2;
            l195 = l3;
            l196 = l4;
            l197 = l5;
            l198 = l6;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            let __t37 = l192;
            let __t38 = l193;
            let __t39 = l194;
            let __t40 = l195;
            let __t41 = l196;
            let __t42 = l197;
            let __t43 = l198;
            return dispatch.tail_step_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(c_map, 15usize, __t37, __t38, __t39, __t40, __t41, __t42, __t43);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l3, host)?;
    l199 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l199, 0u32)?;
    'blk_31: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, l1, l2, l4, l6, host)?;
            l200 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l200, 0u32)?;
            'blk_32: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l201 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l202 = s_i32_0;
                    ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
                    ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
                    l203 = l202;
                    s_i32_0 = ops::i32_load(vm, 0, l200, 8u32)?;
                    vm.deduct_1(host)?;
                    l204 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l200, 12u32)?;
                    l205 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l206 = s_i32_0;
                    ops::i32_store8(vm, 0, l206, 0u32, l201)?;
                    ops::i32_store(vm, 0, l206, 4u32, l203)?;
                    ops::i32_store(vm, 0, l206, 8u32, l204)?;
                    ops::i32_store(vm, 0, l206, 12u32, l205)?;
                    l207 = l206;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l207));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l200, 4u32)?;
            l208 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l209 = s_i32_0;
            ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
            ops::i32_store(vm, 0, l209, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l209, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            vm.deduct_1(host)?;
            l210 = s_i32_1;
            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
            ops::i32_store(vm, 0, l210, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l210, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l210, 16u32, 8101729960644931157i64)?;
            ops::i64_store(vm, 0, l210, 24u32, 2819379189753410149i64)?;
            l211 = l210;
            l212 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l213 = s_i32_1;
            ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
            ops::i32_store(vm, 0, l213, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l213, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l213, 16u32, 39i32)?;
            l214 = l213;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l215 = s_i32_1;
            ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
            ops::i32_store(vm, 0, l215, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l215, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l215, 16u32, l211)?;
            ops::i32_store(vm, 0, l215, 20u32, l212)?;
            ops::i32_store(vm, 0, l215, 24u32, l214)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l209, l215, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l208, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 18usize, s_i32_0, l4, l5, 1i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l216 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l216, 4u32)?;
            'blk_33: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l217 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l218 = s_i32_0;
                    ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
                    ops::i32_store(vm, 0, l218, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l218, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
                    l219 = l218;
                    s_i32_0 = ops::i32_load(vm, 0, l200, 8u32)?;
                    l220 = s_i32_0;
                    l221 = l216;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l222 = s_i32_0;
                    ops::i32_store8(vm, 0, l222, 0u32, l217)?;
                    ops::i32_store(vm, 0, l222, 4u32, l219)?;
                    ops::i32_store(vm, 0, l222, 8u32, l220)?;
                    ops::i32_store(vm, 0, l222, 12u32, l221)?;
                    l223 = l222;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l223));
                } else {
                }
            }
            l224 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l199, 4u32)?;
            l225 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l226 = s_i32_0;
            ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
            ops::i32_store(vm, 0, l226, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l226, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l226, 16u32, l225)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l208, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l226, s_i32_1, host)?;
            l227 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l200, 8u32)?;
            l228 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l229 = s_i32_0;
            ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
            ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
            l230 = l229;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l231 = s_i32_0;
            ops::i32_store8(vm, 0, l231, 0u32, l224)?;
            ops::i32_store(vm, 0, l231, 4u32, l227)?;
            ops::i32_store(vm, 0, l231, 8u32, l228)?;
            ops::i32_store(vm, 0, l231, 12u32, l230)?;
            l232 = l231;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l232));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l3, host)?;
    l233 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l233, 0u32)?;
    'blk_34: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, l1, l2, l4, l6, host)?;
            l234 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l234, 0u32)?;
            'blk_35: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l235 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l236 = s_i32_0;
                    ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
                    ops::i32_store(vm, 0, l236, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l236, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
                    l237 = l236;
                    s_i32_0 = ops::i32_load(vm, 0, l234, 8u32)?;
                    l238 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l234, 12u32)?;
                    l239 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l240 = s_i32_0;
                    ops::i32_store8(vm, 0, l240, 0u32, l235)?;
                    ops::i32_store(vm, 0, l240, 4u32, l237)?;
                    ops::i32_store(vm, 0, l240, 8u32, l238)?;
                    ops::i32_store(vm, 0, l240, 12u32, l239)?;
                    l241 = l240;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l241));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l234, 4u32)?;
            l242 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l243 = s_i32_0;
            ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
            ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l244 = s_i32_1;
            ops::i32_store(vm, 0, l244, 0u32, ops::i32_add(l244, 16i32))?;
            ops::i32_store(vm, 0, l244, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l244, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l244, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l244, 16u32, 8007533669632600386i64)?;
            ops::i64_store(vm, 0, l244, 24u32, 2338053702200485232i64)?;
            ops::i32_store8(vm, 0, l244, 32u32, 39i32)?;
            l245 = l244;
            l246 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l247 = s_i32_1;
            ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
            ops::i32_store(vm, 0, l247, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l247, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l247, 16u32, 39i32)?;
            l248 = l247;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l249 = s_i32_1;
            ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
            ops::i32_store(vm, 0, l249, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l249, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l249, 16u32, l245)?;
            ops::i32_store(vm, 0, l249, 20u32, l246)?;
            ops::i32_store(vm, 0, l249, 24u32, l248)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l243, l249, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l242, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 18usize, s_i32_0, l4, l5, 2i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l250 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l250, 4u32)?;
            'blk_36: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l251 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l252 = s_i32_0;
                    ops::i32_store(vm, 0, l252, 0u32, ops::i32_add(l252, 16i32))?;
                    ops::i32_store(vm, 0, l252, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l252, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l252, 12u32, 1i32)?;
                    l253 = l252;
                    s_i32_0 = ops::i32_load(vm, 0, l234, 8u32)?;
                    l254 = s_i32_0;
                    l255 = l250;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l256 = s_i32_0;
                    ops::i32_store8(vm, 0, l256, 0u32, l251)?;
                    ops::i32_store(vm, 0, l256, 4u32, l253)?;
                    ops::i32_store(vm, 0, l256, 8u32, l254)?;
                    ops::i32_store(vm, 0, l256, 12u32, l255)?;
                    l257 = l256;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l257));
                } else {
                }
            }
            l258 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l233, 4u32)?;
            l259 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l260 = s_i32_0;
            ops::i32_store(vm, 0, l260, 0u32, ops::i32_add(l260, 16i32))?;
            ops::i32_store(vm, 0, l260, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l260, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l260, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l260, 16u32, l259)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l242, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l260, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l242, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, s_i32_1, host)?;
            l261 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l234, 8u32)?;
            l262 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l263 = s_i32_0;
            ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
            ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
            l264 = l263;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l265 = s_i32_0;
            ops::i32_store8(vm, 0, l265, 0u32, l258)?;
            ops::i32_store(vm, 0, l265, 4u32, l261)?;
            ops::i32_store(vm, 0, l265, 8u32, l262)?;
            ops::i32_store(vm, 0, l265, 12u32, l264)?;
            l266 = l265;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l266));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l3, host)?;
    l267 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l267, 0u32)?;
    'blk_37: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 17usize, l0, l1, l2, l4, l6, host)?;
            l268 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l268, 0u32)?;
            'blk_38: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l269 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l270 = s_i32_0;
                    ops::i32_store(vm, 0, l270, 0u32, ops::i32_add(l270, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l270, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l270, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l270, 12u32, 1i32)?;
                    l271 = l270;
                    s_i32_0 = ops::i32_load(vm, 0, l268, 8u32)?;
                    l272 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l268, 12u32)?;
                    l273 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l274 = s_i32_0;
                    ops::i32_store8(vm, 0, l274, 0u32, l269)?;
                    ops::i32_store(vm, 0, l274, 4u32, l271)?;
                    ops::i32_store(vm, 0, l274, 8u32, l272)?;
                    ops::i32_store(vm, 0, l274, 12u32, l273)?;
                    l275 = l274;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l275));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l268, 4u32)?;
            l276 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l277 = s_i32_0;
            ops::i32_store(vm, 0, l277, 0u32, ops::i32_add(l277, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l277, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l277, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l277, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
            l278 = s_i32_1;
            ops::i32_store(vm, 0, l278, 0u32, ops::i32_add(l278, 16i32))?;
            ops::i32_store(vm, 0, l278, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l278, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l278, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l278, 16u32, 2340027244186068308i64)?;
            ops::i64_store(vm, 0, l278, 24u32, 8245937404618567791i64)?;
            ops::i32_store8(vm, 0, l278, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l278, 33u32, 39i32)?;
            l279 = l278;
            l280 = l3;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l281 = s_i32_1;
            ops::i32_store(vm, 0, l281, 0u32, ops::i32_add(l281, 16i32))?;
            ops::i32_store(vm, 0, l281, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l281, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l281, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l281, 16u32, 39i32)?;
            l282 = l281;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l283 = s_i32_1;
            ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
            ops::i32_store(vm, 0, l283, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l283, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l283, 16u32, l279)?;
            ops::i32_store(vm, 0, l283, 20u32, l280)?;
            ops::i32_store(vm, 0, l283, 24u32, l282)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l277, l283, host)?;
            s_i32_4 = ops::i32_load(vm, 0, l276, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_ret_i32(vm, c_map, 18usize, s_i32_0, l4, l5, 3i64, ops::i64_extend_i32_u(s_i32_4), host)?;
            l284 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l284, 4u32)?;
            'blk_39: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l285 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l286 = s_i32_0;
                    ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
                    ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
                    l287 = l286;
                    s_i32_0 = ops::i32_load(vm, 0, l268, 8u32)?;
                    l288 = s_i32_0;
                    l289 = l284;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l290 = s_i32_0;
                    ops::i32_store8(vm, 0, l290, 0u32, l285)?;
                    ops::i32_store(vm, 0, l290, 4u32, l287)?;
                    ops::i32_store(vm, 0, l290, 8u32, l288)?;
                    ops::i32_store(vm, 0, l290, 12u32, l289)?;
                    l291 = l290;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l291));
                } else {
                }
            }
            l292 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l267, 4u32)?;
            l293 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l294 = s_i32_0;
            ops::i32_store(vm, 0, l294, 0u32, ops::i32_add(l294, 16i32))?;
            ops::i32_store(vm, 0, l294, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l294, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l294, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l294, 16u32, l293)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l276, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l294, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l276, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l276, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, s_i32_1, host)?;
            l295 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l268, 8u32)?;
            l296 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l297 = s_i32_0;
            ops::i32_store(vm, 0, l297, 0u32, ops::i32_add(l297, 16i32))?;
            ops::i32_store(vm, 0, l297, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l297, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l297, 12u32, 1i32)?;
            l298 = l297;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l299 = s_i32_0;
            ops::i32_store8(vm, 0, l299, 0u32, l292)?;
            ops::i32_store(vm, 0, l299, 4u32, l295)?;
            ops::i32_store(vm, 0, l299, 8u32, l296)?;
            ops::i32_store(vm, 0, l299, 12u32, l298)?;
            l300 = l299;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l300));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 23usize, l0, l1, l2, l3, l4, l5, l6, host)?;
    l301 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l301, 0u32)?;
    'blk_40: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l301, 1u32)?;
            l302 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l301, 4u32)?;
            l303 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l301, 8u32)?;
            vm.deduct_1(host)?;
            l304 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l301, 12u32)?;
            l305 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l306 = s_i32_0;
            ops::i32_store8(vm, 0, l306, 0u32, l302)?;
            ops::i32_store(vm, 0, l306, 4u32, l303)?;
            ops::i32_store(vm, 0, l306, 8u32, l304)?;
            ops::i32_store(vm, 0, l306, 12u32, l305)?;
            l307 = l306;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l307));
        } else {
        }
    }
    l308 = l0;
    l309 = l1;
    l310 = l2;
    l311 = l3;
    vm.deduct_1(host)?;
    l312 = l4;
    l313 = l5;
    l314 = l6;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    let __t44 = l308;
    let __t45 = l309;
    let __t46 = l310;
    let __t47 = l311;
    let __t48 = l312;
    let __t49 = l313;
    let __t50 = l314;
    return dispatch.tail_step_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(c_map, 24usize, __t44, __t45, __t46, __t47, __t48, __t49, __t50);
    }

    #[inline(never)]
    pub fn f_6580dbdc6c06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i64, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_6580dbdc6c06_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3f35cc07d77d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, s_i64_1, 0i64, 0i32, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l4, 16u32)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l10 = s_i32_0;
            vm.memory_copy(0, 0, l10, l8, 44i32, host)?;
            ops::i64_store(vm, 0, l10, 0u32, l9)?;
            l11 = l10;
            s_i32_0 = ops::i32_load(vm, 0, l4, 24u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l5)?;
            ops::i32_store(vm, 0, l13, 4u32, l7)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l14);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l4, 16u32)?;
    l15 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_ge_u(l15, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = l1;
            l20 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l21 = s_i32_0;
            vm.memory_copy(0, 0, l21, l19, 44i32, host)?;
            ops::i64_store(vm, 0, l21, 0u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 8319104478871053600i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 8462094513222872937i64)?;
            ops::i32_store8(vm, 0, l23, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l23, 41u32, 100i32)?;
            ops::i32_store8(vm, 0, l23, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l23, 43u32, 69i32)?;
            ops::i32_store8(vm, 0, l23, 44u32, 79i32)?;
            ops::i32_store8(vm, 0, l23, 45u32, 70i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l16)?;
            ops::i32_store(vm, 0, l25, 4u32, l18)?;
            ops::i32_store(vm, 0, l25, 8u32, l22)?;
            ops::i32_store(vm, 0, l25, 12u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l15, host)?;
    l27 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l15, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l1, s_i64_1, 0i32, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    l29 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l27, 24u32)?;
    l30 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l27, 32u32)?;
    l31 = s_i64_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l32 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l33 = s_i32_0;
            l34 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l32)?;
            ops::i32_store(vm, 0, l37, 4u32, l33)?;
            ops::i32_store(vm, 0, l37, 8u32, l34)?;
            ops::i32_store(vm, 0, l37, 12u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l38);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l39 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = ops::i32_load(vm, 0, l27, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            l40 = s_i32_0;
            l41 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l39)?;
            ops::i32_store(vm, 0, l44, 4u32, l40)?;
            ops::i32_store(vm, 0, l44, 8u32, l41)?;
            ops::i32_store(vm, 0, l44, 12u32, l43)?;
            l45 = l44;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l45);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, s_i32_1, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, s_i32_1, host)?;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l46 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            l49 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l51 = s_i32_1;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l51, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l51, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l51, 24u32, 7883951805416105061i64)?;
            ops::i64_store(vm, 0, l51, 32u32, 7307221376650540137i64)?;
            ops::i32_store8(vm, 0, l51, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l51, 41u32, 101i32)?;
            ops::i32_store8(vm, 0, l51, 42u32, 32i32)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l52 = s_i32_2;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l52, 16u32, 7598543875853023333i64)?;
            ops::i64_store(vm, 0, l52, 24u32, 7286951059533098607i64)?;
            ops::i64_store(vm, 0, l52, 32u32, 2334102057442963576i64)?;
            ops::i32_store8(vm, 0, l52, 40u32, 97i32)?;
            ops::i32_store8(vm, 0, l52, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l52, 42u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l51, l52, host)?;
            l53 = s_i32_1;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l30, l31, host)?;
            l54 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l55 = s_i32_1;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l55, 16u32, l53)?;
            ops::i32_store(vm, 0, l55, 20u32, l54)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l50, l55, host)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store8(vm, 0, l57, 0u32, l46)?;
            ops::i32_store(vm, 0, l57, 4u32, l48)?;
            ops::i32_store(vm, 0, l57, 8u32, l49)?;
            ops::i32_store(vm, 0, l57, 12u32, l56)?;
            l58 = l57;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l58);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
    l59 = s_i32_0;
    s_i32_3 = ops::i32_load(vm, 0, l59, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i64_i64_i32_ret_i32(vm, c_map, 13usize, l0, l28, l15, s_i32_3, l30, l31, l2, host)?;
    l60 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l61 = l60;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l61);
        } else {
        }
    }
    l62 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l59, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, s_i64_1, host)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
    l64 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    l66 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i32_store8(vm, 0, l67, 0u32, l62)?;
    ops::i32_store(vm, 0, l67, 4u32, l63)?;
    ops::i32_store(vm, 0, l67, 8u32, l64)?;
    ops::i32_store(vm, 0, l67, 12u32, l66)?;
    l68 = l67;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l68);
    }

    #[inline(never)]
    pub fn f_d6fa0fc789c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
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
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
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
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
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
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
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
    let mut l197: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l6, 24u32)?;
    l7 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, 1i64, host)?;
    l8 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
                    s_i32_0 = ops::i64_eq(s_i64_0, l7);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            l9 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, s_i32_1, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, s_i32_1, host)?;
                        }
                    }
                }
            }
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l8, host)?;
                    l10 = s_i32_0;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    l14 = l1;
                    l15 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l16 = s_i32_0;
                    vm.memory_copy(0, 0, l16, l14, 44i32, host)?;
                    ops::i64_store(vm, 0, l16, 0u32, l15)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 52i32, host)?;
                    l19 = s_i32_1;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 36i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 36i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l19, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l19, 24u32, 7954882443253671013i64)?;
                    ops::i64_store(vm, 0, l19, 32u32, 8315179998406142240i64)?;
                    ops::i64_store(vm, 0, l19, 40u32, 7810757299309389684i64)?;
                    ops::i32_store8(vm, 0, l19, 48u32, 32i32)?;
                    ops::i32_store8(vm, 0, l19, 49u32, 97i32)?;
                    ops::i32_store8(vm, 0, l19, 50u32, 116i32)?;
                    ops::i32_store8(vm, 0, l19, 51u32, 32i32)?;
                    l20 = l19;
                    s_i64_1 = ops::i64_load(vm, 0, l10, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l10, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l21 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l22 = s_i32_1;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l22, 16u32, l20)?;
                    ops::i32_store(vm, 0, l22, 20u32, l21)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, l22, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l11)?;
                    ops::i32_store(vm, 0, l24, 4u32, l13)?;
                    ops::i32_store(vm, 0, l24, 8u32, l17)?;
                    ops::i32_store(vm, 0, l24, 12u32, l23)?;
                    l25 = l24;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l25);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l8, 1i64, host)?;
            l8 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l27 = l1;
    l28 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l29 = s_i32_0;
    vm.memory_copy(0, 0, l29, l27, 44i32, host)?;
    ops::i64_store(vm, 0, l29, 0u32, l28)?;
    l26 = l29;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
    l30 = s_i32_0;
    l31 = 0i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, 4i64, host)?;
    l32 = s_i64_0;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_7;
            }
            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l2, 0i32, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l34 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    l37 = l26;
                    s_i64_0 = ops::i64_load(vm, 0, l33, 16u32)?;
                    l38 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l39 = s_i32_0;
                    vm.memory_copy(0, 0, l39, l37, 44i32, host)?;
                    ops::i64_store(vm, 0, l39, 0u32, l38)?;
                    l40 = l39;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 24u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l34)?;
                    ops::i32_store(vm, 0, l42, 4u32, l36)?;
                    ops::i32_store(vm, 0, l42, 8u32, l40)?;
                    ops::i32_store(vm, 0, l42, 12u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l43);
                } else {
                }
            }
            l44 = l26;
            s_i64_0 = ops::i64_load(vm, 0, l33, 16u32)?;
            l45 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l46 = s_i32_0;
            vm.memory_copy(0, 0, l46, l44, 44i32, host)?;
            ops::i64_store(vm, 0, l46, 0u32, l45)?;
            l26 = l46;
            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_10: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_7;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l47 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l47, 32u32)?;
            'blk_11: {
                if ops::i64_le_u(s_i64_0, l2) != 0 {
                    break 'blk_7;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l47, 32u32)?;
            'blk_12: {
                if ops::i64_ne(s_i64_0, l32) != 0 {
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    l51 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l53 = s_i32_1;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 8386111998636879465i64)?;
                    ops::i32_store8(vm, 0, l53, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l53, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l53, 34u32, 110i32)?;
                    ops::i32_store8(vm, 0, l53, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l53, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l53, 37u32, 116i32)?;
                    ops::i32_store8(vm, 0, l53, 38u32, 32i32)?;
                    l54 = l53;
                    s_i64_1 = ops::i64_load(vm, 0, l47, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l47, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l55 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 54i32, host)?;
                    l56 = s_i32_1;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 38i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 38i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l56, 16u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l56, 24u32, 7070694796077397031i64)?;
                    ops::i64_store(vm, 0, l56, 32u32, 8675384376904871788i64)?;
                    ops::i64_store(vm, 0, l56, 40u32, 7142819395916752240i64)?;
                    ops::i32_store8(vm, 0, l56, 48u32, 111i32)?;
                    ops::i32_store8(vm, 0, l56, 49u32, 108i32)?;
                    ops::i32_store8(vm, 0, l56, 50u32, 117i32)?;
                    ops::i32_store8(vm, 0, l56, 51u32, 109i32)?;
                    ops::i32_store8(vm, 0, l56, 52u32, 110i32)?;
                    ops::i32_store8(vm, 0, l56, 53u32, 32i32)?;
                    l57 = l56;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l32, host)?;
                    l58 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 31i32, host)?;
                    l59 = s_i32_1;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l59, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l59, 24u32, 99i32)?;
                    ops::i32_store8(vm, 0, l59, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l59, 26u32, 108i32)?;
                    ops::i32_store8(vm, 0, l59, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l59, 28u32, 109i32)?;
                    ops::i32_store8(vm, 0, l59, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l59, 30u32, 32i32)?;
                    l60 = l59;
                    s_i64_1 = ops::i64_load(vm, 0, l47, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_1, host)?;
                    l61 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l62 = s_i32_1;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l62, 16u32, 41i32)?;
                    l63 = l62;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l64 = s_i32_1;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 7i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l64, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l64, 16u32, l54)?;
                    ops::i32_store(vm, 0, l64, 20u32, l55)?;
                    ops::i32_store(vm, 0, l64, 24u32, l57)?;
                    ops::i32_store(vm, 0, l64, 28u32, l58)?;
                    ops::i32_store(vm, 0, l64, 32u32, l60)?;
                    ops::i32_store(vm, 0, l64, 36u32, l61)?;
                    ops::i32_store(vm, 0, l64, 40u32, l63)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l52, l64, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store8(vm, 0, l66, 0u32, l48)?;
                    ops::i32_store(vm, 0, l66, 4u32, l50)?;
                    ops::i32_store(vm, 0, l66, 8u32, l51)?;
                    ops::i32_store(vm, 0, l66, 12u32, l65)?;
                    l67 = l66;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l67);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 18i32, host)?;
                    l68 = s_i32_1;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l68, 16u32, 105i32)?;
                    ops::i32_store8(vm, 0, l68, 17u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l68, host)?;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l69 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    l71 = l70;
                    l72 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 43i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 27i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 27i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l74, 24u32, 7310503448857356064i64)?;
                    ops::i64_store(vm, 0, l74, 32u32, 2334398843973563507i64)?;
                    ops::i32_store8(vm, 0, l74, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l74, 41u32, 116i32)?;
                    ops::i32_store8(vm, 0, l74, 42u32, 32i32)?;
                    l75 = l74;
                    s_i64_1 = ops::i64_load(vm, 0, l47, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l47, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l76 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l77 = s_i32_1;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l77, 16u32, l75)?;
                    ops::i32_store(vm, 0, l77, 20u32, l76)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l77, host)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l69)?;
                    ops::i32_store(vm, 0, l79, 4u32, l71)?;
                    ops::i32_store(vm, 0, l79, 8u32, l72)?;
                    ops::i32_store(vm, 0, l79, 12u32, l78)?;
                    l80 = l79;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l80);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l47, 32u32)?;
            l81 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l47, 24u32)?;
            l82 = s_i64_0;
            l83 = l26;
            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
            l84 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l85 = s_i32_0;
            vm.memory_copy(0, 0, l85, l83, 44i32, host)?;
            ops::i64_store(vm, 0, l85, 0u32, l84)?;
            l26 = l85;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_15;
                    }
                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    l86 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l86, 32u32)?;
                    'blk_17: {
                        if ops::i64_le_u(s_i64_0, l2) != 0 {
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l86, 24u32)?;
                    'blk_18: {
                        if ops::i64_ne(s_i64_0, l82) != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l86, 32u32)?;
                            s_i32_0 = ops::i64_le_u(s_i64_0, l81);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_19: {
                        if s_i32_0 != 0 {
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, 0i64, 0i32, host)?;
                            l87 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l87, 0u32)?;
                            'blk_21: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l88 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    l91 = l26;
                                    s_i64_0 = ops::i64_load(vm, 0, l87, 16u32)?;
                                    l92 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                                    l93 = s_i32_0;
                                    vm.memory_copy(0, 0, l93, l91, 44i32, host)?;
                                    ops::i64_store(vm, 0, l93, 0u32, l92)?;
                                    l94 = l93;
                                    s_i32_0 = ops::i32_load(vm, 0, l87, 24u32)?;
                                    l95 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l96 = s_i32_0;
                                    ops::i32_store8(vm, 0, l96, 0u32, l88)?;
                                    ops::i32_store(vm, 0, l96, 4u32, l90)?;
                                    ops::i32_store(vm, 0, l96, 8u32, l94)?;
                                    ops::i32_store(vm, 0, l96, 12u32, l95)?;
                                    l97 = l96;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l97);
                                } else {
                                }
                            }
                            l98 = l26;
                            s_i64_0 = ops::i64_load(vm, 0, l87, 16u32)?;
                            l99 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                            l100 = s_i32_0;
                            vm.memory_copy(0, 0, l100, l98, 44i32, host)?;
                            ops::i64_store(vm, 0, l100, 0u32, l99)?;
                            l26 = l100;
                            continue 'blk_16;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l101 = l26;
                            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
                            l102 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                            l103 = s_i32_0;
                            vm.memory_copy(0, 0, l103, l101, 44i32, host)?;
                            ops::i64_store(vm, 0, l103, 0u32, l102)?;
                            l26 = l103;
                            break 'blk_15;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, l26, 0i32, host)?;
                    l104 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l105 = l104;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l105);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l104, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l30, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l104, 8u32)?;
                    l26 = s_i32_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, 0i64, 0i32, host)?;
            l106 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
            'blk_24: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l107 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    l109 = l108;
                    l110 = l26;
                    s_i64_0 = ops::i64_load(vm, 0, l106, 16u32)?;
                    l111 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l112 = s_i32_0;
                    vm.memory_copy(0, 0, l112, l110, 44i32, host)?;
                    ops::i64_store(vm, 0, l112, 0u32, l111)?;
                    l113 = l112;
                    s_i32_0 = ops::i32_load(vm, 0, l106, 24u32)?;
                    l114 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store8(vm, 0, l115, 0u32, l107)?;
                    ops::i32_store(vm, 0, l115, 4u32, l109)?;
                    ops::i32_store(vm, 0, l115, 8u32, l113)?;
                    ops::i32_store(vm, 0, l115, 12u32, l114)?;
                    l116 = l115;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l116);
                } else {
                }
            }
            l117 = l26;
            s_i64_0 = ops::i64_load(vm, 0, l106, 16u32)?;
            l118 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l119 = s_i32_0;
            vm.memory_copy(0, 0, l119, l117, 44i32, host)?;
            ops::i64_store(vm, 0, l119, 0u32, l118)?;
            l26 = l119;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_25: {
                if ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 32u32)?;
                    'blk_26: {
                        if ops::i64_eq(s_i64_0, l81) != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
                                    l120 = s_i32_1;
                                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                                    ops::i32_store(vm, 0, l120, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l120, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l120, 16u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l120, 17u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l120, 18u32, 116i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l120, host)?;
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
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    l121 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l121, 24u32)?;
                    l122 = s_i64_0;
                    l123 = l26;
                    s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
                    l124 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l125 = s_i32_0;
                    vm.memory_copy(0, 0, l125, l123, 44i32, host)?;
                    ops::i64_store(vm, 0, l125, 0u32, l124)?;
                    l26 = l125;
                    s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_29: {
                        if ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
                            'blk_30: {
                                if ops::i64_eq(s_i64_0, l122) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 32u32)?;
                                    s_i32_0 = ops::i64_gt_u(s_i64_0, l81);
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_31: {
                        if s_i32_0 != 0 {
                            s_i64_1 = ops::i64_load(vm, 0, l26, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l126 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    l127 = l26;
                                    s_i64_0 = ops::i64_load(vm, 0, l26, 0u32)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1i64, host)?;
                                    l128 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                                    l129 = s_i32_0;
                                    vm.memory_copy(0, 0, l129, l127, 44i32, host)?;
                                    ops::i64_store(vm, 0, l129, 0u32, l128)?;
                                    l26 = l129;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                    'blk_33: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l126, 4u32)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                                            l130 = s_i32_1;
                                            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                            ops::i32_store(vm, 0, l130, 4u32, 5i32)?;
                                            ops::i32_store(vm, 0, l130, 8u32, 5i32)?;
                                            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l130, 16u32, 102i32)?;
                                            ops::i32_store8(vm, 0, l130, 17u32, 97i32)?;
                                            ops::i32_store8(vm, 0, l130, 18u32, 117i32)?;
                                            ops::i32_store8(vm, 0, l130, 19u32, 108i32)?;
                                            ops::i32_store8(vm, 0, l130, 20u32, 116i32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l130, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l131 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l132 = s_i32_0;
                                            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
                                            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
                                            l133 = l132;
                                            l134 = l26;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l135 = s_i32_0;
                                            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                                            ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 38i32, host)?;
                                            l136 = s_i32_1;
                                            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                                            ops::i32_store(vm, 0, l136, 4u32, 22i32)?;
                                            ops::i32_store(vm, 0, l136, 8u32, 22i32)?;
                                            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                                            ops::i64_store(vm, 0, l136, 16u32, 8458153864757341991i64)?;
                                            ops::i64_store(vm, 0, l136, 24u32, 2819374764524008556i64)?;
                                            ops::i32_store8(vm, 0, l136, 32u32, 116i32)?;
                                            ops::i32_store8(vm, 0, l136, 33u32, 101i32)?;
                                            ops::i32_store8(vm, 0, l136, 34u32, 115i32)?;
                                            ops::i32_store8(vm, 0, l136, 35u32, 116i32)?;
                                            ops::i32_store8(vm, 0, l136, 36u32, 39i32)?;
                                            ops::i32_store8(vm, 0, l136, 37u32, 32i32)?;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                                            l137 = s_i32_2;
                                            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                                            ops::i32_store(vm, 0, l137, 4u32, 23i32)?;
                                            ops::i32_store(vm, 0, l137, 8u32, 23i32)?;
                                            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                                            ops::i64_store(vm, 0, l137, 16u32, 7575181478304115810i64)?;
                                            ops::i64_store(vm, 0, l137, 24u32, 7235422519982170227i64)?;
                                            ops::i32_store8(vm, 0, l137, 32u32, 100i32)?;
                                            ops::i32_store8(vm, 0, l137, 33u32, 101i32)?;
                                            ops::i32_store8(vm, 0, l137, 34u32, 110i32)?;
                                            ops::i32_store8(vm, 0, l137, 35u32, 32i32)?;
                                            ops::i32_store8(vm, 0, l137, 36u32, 105i32)?;
                                            ops::i32_store8(vm, 0, l137, 37u32, 110i32)?;
                                            ops::i32_store8(vm, 0, l137, 38u32, 32i32)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l136, l137, host)?;
                                            l138 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                            l139 = s_i32_1;
                                            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                                            ops::i32_store(vm, 0, l139, 4u32, 12i32)?;
                                            ops::i32_store(vm, 0, l139, 8u32, 12i32)?;
                                            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                                            ops::i64_store(vm, 0, l139, 16u32, 3684035090668680275i64)?;
                                            ops::i32_store8(vm, 0, l139, 24u32, 32i32)?;
                                            ops::i32_store8(vm, 0, l139, 25u32, 97i32)?;
                                            ops::i32_store8(vm, 0, l139, 26u32, 116i32)?;
                                            ops::i32_store8(vm, 0, l139, 27u32, 32i32)?;
                                            l140 = l139;
                                            s_i64_1 = ops::i64_load(vm, 0, l126, 24u32)?;
                                            s_i64_2 = ops::i64_load(vm, 0, l126, 32u32)?;
                                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                                            l141 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                            l142 = s_i32_1;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                                            ops::i32_store(vm, 0, l142, 4u32, 3i32)?;
                                            ops::i32_store(vm, 0, l142, 8u32, 3i32)?;
                                            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l142, 16u32, l138)?;
                                            ops::i32_store(vm, 0, l142, 20u32, l140)?;
                                            ops::i32_store(vm, 0, l142, 24u32, l141)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l135, l142, host)?;
                                            l143 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l144 = s_i32_0;
                                            ops::i32_store8(vm, 0, l144, 0u32, l131)?;
                                            ops::i32_store(vm, 0, l144, 4u32, l133)?;
                                            ops::i32_store(vm, 0, l144, 8u32, l134)?;
                                            ops::i32_store(vm, 0, l144, 12u32, l143)?;
                                            l145 = l144;
                                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                                            return Ok(l145);
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l0, l26, 0i32, host)?;
                                            l146 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
                                            'blk_35: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l147 = l146;
                                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                                    return Ok(l147);
                                                } else {
                                                }
                                            }
                                            s_i32_1 = ops::i32_load(vm, 0, l146, 4u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l30, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
                                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
                                            l148 = s_i64_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                            'blk_36: {
                                                if ops::i64_lt_u(l148, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l148, host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_37: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l148, 1i64, host)?;
                                                    l148 = s_i64_0;
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l146, 8u32)?;
                                            l149 = s_i32_0;
                                            l150 = l148;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                                            l151 = s_i32_0;
                                            vm.memory_copy(0, 0, l151, l149, 44i32, host)?;
                                            ops::i64_store(vm, 0, l151, 0u32, l150)?;
                                            l26 = l151;
                                        }
                                    }
                                }
                            }
                        } else {
                            'blk_38: {
                                if l3 != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
                                } else {
                                    l152 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l153 = s_i32_0;
                                    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                                    ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                                    l154 = l153;
                                    l155 = l26;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l156 = s_i32_0;
                                    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                                    ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 40i32, host)?;
                                    l157 = s_i32_1;
                                    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                                    ops::i32_store(vm, 0, l157, 4u32, 24i32)?;
                                    ops::i32_store(vm, 0, l157, 8u32, 24i32)?;
                                    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l157, 16u32, 2334956331002456397i64)?;
                                    ops::i64_store(vm, 0, l157, 24u32, 7234316346693023845i64)?;
                                    ops::i64_store(vm, 0, l157, 32u32, 2338623232362770208i64)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 42i32, host)?;
                                    l158 = s_i32_2;
                                    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                                    ops::i32_store(vm, 0, l158, 4u32, 26i32)?;
                                    ops::i32_store(vm, 0, l158, 8u32, 26i32)?;
                                    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l158, 16u32, 7598543875853023333i64)?;
                                    ops::i64_store(vm, 0, l158, 24u32, 8243122676036562543i64)?;
                                    ops::i64_store(vm, 0, l158, 32u32, 6998637202073659168i64)?;
                                    ops::i32_store8(vm, 0, l158, 40u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l158, 41u32, 32i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l157, l158, host)?;
                                    l159 = s_i32_1;
                                    s_i64_1 = ops::i64_load(vm, 0, l121, 24u32)?;
                                    s_i64_2 = ops::i64_load(vm, 0, l121, 32u32)?;
                                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                                    l160 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                                    l161 = s_i32_1;
                                    ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                                    ops::i32_store(vm, 0, l161, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l161, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l161, 16u32, l159)?;
                                    ops::i32_store(vm, 0, l161, 20u32, l160)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l156, l161, host)?;
                                    l162 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l163 = s_i32_0;
                                    ops::i32_store8(vm, 0, l163, 0u32, l152)?;
                                    ops::i32_store(vm, 0, l163, 4u32, l154)?;
                                    ops::i32_store(vm, 0, l163, 8u32, l155)?;
                                    ops::i32_store(vm, 0, l163, 12u32, l162)?;
                                    l164 = l163;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l164);
                                }
                            }
                        }
                    }
                } else {
                    'blk_39: {
                        if l3 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
                        } else {
                            l165 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l166 = s_i32_0;
                            ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                            ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                            l167 = l166;
                            l168 = l26;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l169 = s_i32_0;
                            ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                            ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 55i32, host)?;
                            l170 = s_i32_1;
                            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                            ops::i32_store(vm, 0, l170, 4u32, 39i32)?;
                            ops::i32_store(vm, 0, l170, 8u32, 39i32)?;
                            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l170, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l170, 24u32, 6998637202073659168i64)?;
                            ops::i64_store(vm, 0, l170, 32u32, 7955933237038380134i64)?;
                            ops::i64_store(vm, 0, l170, 40u32, 7142837047981776935i64)?;
                            ops::i32_store8(vm, 0, l170, 48u32, 97i32)?;
                            ops::i32_store8(vm, 0, l170, 49u32, 115i32)?;
                            ops::i32_store8(vm, 0, l170, 50u32, 101i32)?;
                            ops::i32_store8(vm, 0, l170, 51u32, 32i32)?;
                            ops::i32_store8(vm, 0, l170, 52u32, 97i32)?;
                            ops::i32_store8(vm, 0, l170, 53u32, 116i32)?;
                            ops::i32_store8(vm, 0, l170, 54u32, 32i32)?;
                            l171 = l170;
                            s_i64_1 = ops::i64_load(vm, 0, l47, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l47, 32u32)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                            l172 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                            l173 = s_i32_1;
                            ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                            ops::i32_store(vm, 0, l173, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l173, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l173, 16u32, l171)?;
                            ops::i32_store(vm, 0, l173, 20u32, l172)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l169, l173, host)?;
                            l174 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l175 = s_i32_0;
                            ops::i32_store8(vm, 0, l175, 0u32, l165)?;
                            ops::i32_store(vm, 0, l175, 4u32, l167)?;
                            ops::i32_store(vm, 0, l175, 8u32, l168)?;
                            ops::i32_store(vm, 0, l175, 12u32, l174)?;
                            l176 = l175;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l176);
                        }
                    }
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l30, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l31, 1i64, host)?;
            l31 = s_i64_0;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_40: {
        if ops::i64_eq(l31, 0i64) != 0 {
            l177 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l178 = s_i32_0;
            ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
            ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
            l179 = l178;
            l180 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l181 = s_i32_0;
            ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
            ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l182 = s_i32_1;
            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
            ops::i32_store(vm, 0, l182, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l182, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l182, 16u32, 7070694796077397031i64)?;
            ops::i64_store(vm, 0, l182, 24u32, 2338600898380656492i64)?;
            l183 = l182;
            s_i64_1 = ops::i64_load(vm, 0, l6, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l6, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l184 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 57i32, host)?;
            l185 = s_i32_1;
            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
            ops::i32_store(vm, 0, l185, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l185, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l185, 16u32, 8026294645429726496i64)?;
            ops::i64_store(vm, 0, l185, 24u32, 8386019639727060078i64)?;
            ops::i64_store(vm, 0, l185, 32u32, 8007528176368839712i64)?;
            ops::i64_store(vm, 0, l185, 40u32, 2316941931212465518i64)?;
            ops::i64_store(vm, 0, l185, 48u32, 8314035378146469236i64)?;
            ops::i32_store8(vm, 0, l185, 56u32, 101i32)?;
            l186 = l185;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l187 = s_i32_1;
            ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
            ops::i32_store(vm, 0, l187, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l187, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l187, 16u32, l183)?;
            ops::i32_store(vm, 0, l187, 20u32, l184)?;
            ops::i32_store(vm, 0, l187, 24u32, l186)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l181, l187, host)?;
            l188 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l189 = s_i32_0;
            ops::i32_store8(vm, 0, l189, 0u32, l177)?;
            ops::i32_store(vm, 0, l189, 4u32, l179)?;
            ops::i32_store(vm, 0, l189, 8u32, l180)?;
            ops::i32_store(vm, 0, l189, 12u32, l188)?;
            l190 = l189;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l190);
        } else {
        }
    }
    l191 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l30, host)?;
    l192 = s_i32_0;
    l193 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l194 = s_i32_0;
    ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
    ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
    l195 = l194;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l196 = s_i32_0;
    ops::i32_store8(vm, 0, l196, 0u32, l191)?;
    ops::i32_store(vm, 0, l196, 4u32, l192)?;
    ops::i32_store(vm, 0, l196, 8u32, l193)?;
    ops::i32_store(vm, 0, l196, 12u32, l195)?;
    l197 = l196;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l197);
    }

    #[inline(never)]
    pub fn f_cda5ba7ffba4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i64, p7: i64, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
    let mut l7: i64 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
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
    let mut l126: i64 = 0i64;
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
    let mut l139: i64 = 0i64;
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
    let mut l193: i64 = 0i64;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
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
    let mut l220: i64 = 0i64;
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
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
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
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l9 = s_i32_0;
    l10 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 0i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l12 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l7, 4i64, host)?;
    l13 = s_i64_0;
    l14 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l15 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l15, 32u32)?;
            'blk_3: {
                if ops::i64_le_u(s_i64_0, l7) != 0 {
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    l21 = l10;
                    l22 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l23 = s_i32_0;
                    vm.memory_copy(0, 0, l23, l21, 44i32, host)?;
                    ops::i32_store(vm, 0, l23, 12u32, l22)?;
                    l24 = l23;
                    l25 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l26 = s_i32_0;
                    vm.memory_copy(0, 0, l26, l24, 44i32, host)?;
                    ops::i32_store(vm, 0, l26, 16u32, l25)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
                    l29 = s_i32_1;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l29, 16u32, 2334393381065944914i64)?;
                    ops::i32_store8(vm, 0, l29, 24u32, 39i32)?;
                    l30 = l29;
                    l31 = l4;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                    l32 = s_i32_1;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l32, 16u32, 39i32)?;
                    ops::i32_store8(vm, 0, l32, 17u32, 32i32)?;
                    ops::i32_store8(vm, 0, l32, 18u32, 97i32)?;
                    ops::i32_store8(vm, 0, l32, 19u32, 116i32)?;
                    ops::i32_store8(vm, 0, l32, 20u32, 32i32)?;
                    l33 = l32;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
                    l34 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 34i32, host)?;
                    l35 = s_i32_1;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l35, 16u32, 2336912048654477344i64)?;
                    ops::i64_store(vm, 0, l35, 24u32, 8026013191944301925i64)?;
                    ops::i32_store8(vm, 0, l35, 32u32, 100i32)?;
                    ops::i32_store8(vm, 0, l35, 33u32, 121i32)?;
                    l36 = l35;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l37, 16u32, l30)?;
                    ops::i32_store(vm, 0, l37, 20u32, l31)?;
                    ops::i32_store(vm, 0, l37, 24u32, l33)?;
                    ops::i32_store(vm, 0, l37, 28u32, l34)?;
                    ops::i32_store(vm, 0, l37, 32u32, l36)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, l37, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l16)?;
                    ops::i32_store(vm, 0, l39, 4u32, l18)?;
                    ops::i32_store(vm, 0, l39, 8u32, l20)?;
                    ops::i32_store(vm, 0, l39, 12u32, l27)?;
                    ops::i32_store(vm, 0, l39, 16u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l40);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l7, 0i32, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
                    'blk_5: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l42 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                            l44 = l43;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                            l46 = l45;
                            l47 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l41, 16u32)?;
                            l48 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                            l49 = s_i32_0;
                            vm.memory_copy(0, 0, l49, l47, 44i32, host)?;
                            ops::i64_store(vm, 0, l49, 0u32, l48)?;
                            l50 = l49;
                            l51 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                            l52 = s_i32_0;
                            vm.memory_copy(0, 0, l52, l50, 44i32, host)?;
                            ops::i32_store(vm, 0, l52, 12u32, l51)?;
                            l53 = l52;
                            l54 = l3;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                            l55 = s_i32_0;
                            vm.memory_copy(0, 0, l55, l53, 44i32, host)?;
                            ops::i32_store(vm, 0, l55, 16u32, l54)?;
                            l56 = l55;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 24u32)?;
                            l57 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store8(vm, 0, l58, 0u32, l42)?;
                            ops::i32_store(vm, 0, l58, 4u32, l44)?;
                            ops::i32_store(vm, 0, l58, 8u32, l46)?;
                            ops::i32_store(vm, 0, l58, 12u32, l56)?;
                            ops::i32_store(vm, 0, l58, 16u32, l57)?;
                            l59 = l58;
                            vm.set_mapped_i32(g_map, 0usize, l9)?;
                            return Ok(l59);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l12, s_i32_1, host)?;
                    l60 = l10;
                    s_i64_0 = ops::i64_load(vm, 0, l41, 16u32)?;
                    l61 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l62 = s_i32_0;
                    vm.memory_copy(0, 0, l62, l60, 44i32, host)?;
                    ops::i64_store(vm, 0, l62, 0u32, l61)?;
                    l10 = l62;
                    continue 'blk_2;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l15, 32u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, l13) != 0 {
                    l63 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    l67 = l66;
                    l68 = l10;
                    l69 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l70 = s_i32_0;
                    vm.memory_copy(0, 0, l70, l68, 44i32, host)?;
                    ops::i32_store(vm, 0, l70, 12u32, l69)?;
                    l71 = l70;
                    l72 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l73 = s_i32_0;
                    vm.memory_copy(0, 0, l73, l71, 44i32, host)?;
                    ops::i32_store(vm, 0, l73, 16u32, l72)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l76 = s_i32_1;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l76, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l76, 24u32, 8386111998636879465i64)?;
                    ops::i32_store8(vm, 0, l76, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l76, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l76, 34u32, 110i32)?;
                    ops::i32_store8(vm, 0, l76, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l76, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l76, 37u32, 116i32)?;
                    ops::i32_store8(vm, 0, l76, 38u32, 32i32)?;
                    l77 = l76;
                    s_i64_1 = ops::i64_load(vm, 0, l15, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l15, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l78 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 33i32, host)?;
                    l79 = s_i32_1;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l79, 24u32, 2334393381065944946i64)?;
                    ops::i32_store8(vm, 0, l79, 32u32, 39i32)?;
                    l80 = l79;
                    l81 = l4;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                    l82 = s_i32_1;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l82, 16u32, 7162254444798156839i64)?;
                    ops::i64_store(vm, 0, l82, 24u32, 8461260271458215284i64)?;
                    ops::i32_store8(vm, 0, l82, 32u32, 109i32)?;
                    ops::i32_store8(vm, 0, l82, 33u32, 110i32)?;
                    ops::i32_store8(vm, 0, l82, 34u32, 32i32)?;
                    l83 = l82;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l13, host)?;
                    l84 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 31i32, host)?;
                    l85 = s_i32_1;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l85, 16u32, 2334111957543952428i64)?;
                    ops::i32_store8(vm, 0, l85, 24u32, 99i32)?;
                    ops::i32_store8(vm, 0, l85, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l85, 26u32, 108i32)?;
                    ops::i32_store8(vm, 0, l85, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l85, 28u32, 109i32)?;
                    ops::i32_store8(vm, 0, l85, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l85, 30u32, 32i32)?;
                    l86 = l85;
                    s_i64_1 = ops::i64_load(vm, 0, l15, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_1, host)?;
                    l87 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l88 = s_i32_1;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l88, 16u32, 41i32)?;
                    l89 = l88;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 52i32, host)?;
                    l90 = s_i32_1;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l90, 16u32, l77)?;
                    ops::i32_store(vm, 0, l90, 20u32, l78)?;
                    ops::i32_store(vm, 0, l90, 24u32, l80)?;
                    ops::i32_store(vm, 0, l90, 28u32, l81)?;
                    ops::i32_store(vm, 0, l90, 32u32, l83)?;
                    ops::i32_store(vm, 0, l90, 36u32, l84)?;
                    ops::i32_store(vm, 0, l90, 40u32, l86)?;
                    ops::i32_store(vm, 0, l90, 44u32, l87)?;
                    ops::i32_store(vm, 0, l90, 48u32, l89)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l75, l90, host)?;
                    l91 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store8(vm, 0, l92, 0u32, l63)?;
                    ops::i32_store(vm, 0, l92, 4u32, l65)?;
                    ops::i32_store(vm, 0, l92, 8u32, l67)?;
                    ops::i32_store(vm, 0, l92, 12u32, l74)?;
                    ops::i32_store(vm, 0, l92, 16u32, l91)?;
                    l93 = l92;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l93);
                } else {
                }
            }
            l14 = 1i32;
            break 'blk_1;
            break 'blk_2;
        }
    }
    'blk_7: {
        if ops::i32_eqz(l14) != 0 {
            l94 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l95 = s_i32_0;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            l96 = l95;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            l99 = l10;
            l100 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l101 = s_i32_0;
            vm.memory_copy(0, 0, l101, l99, 44i32, host)?;
            ops::i32_store(vm, 0, l101, 12u32, l100)?;
            l102 = l101;
            l103 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l104 = s_i32_0;
            vm.memory_copy(0, 0, l104, l102, 44i32, host)?;
            ops::i32_store(vm, 0, l104, 16u32, l103)?;
            l105 = l104;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
            l107 = s_i32_1;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l107, 16u32, 2334393381065944914i64)?;
            ops::i32_store8(vm, 0, l107, 24u32, 39i32)?;
            l108 = l107;
            l109 = l4;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l110, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l110, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l110, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l110, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l110, 20u32, 32i32)?;
            l111 = l110;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
            l112 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 41i32, host)?;
            l113 = s_i32_1;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l113, 16u32, 7234303152485659168i64)?;
            ops::i64_store(vm, 0, l113, 24u32, 8388366761456518432i64)?;
            ops::i64_store(vm, 0, l113, 32u32, 7237111017740005224i64)?;
            ops::i32_store8(vm, 0, l113, 40u32, 121i32)?;
            l114 = l113;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
            l115 = s_i32_1;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l115, 16u32, l108)?;
            ops::i32_store(vm, 0, l115, 20u32, l109)?;
            ops::i32_store(vm, 0, l115, 24u32, l111)?;
            ops::i32_store(vm, 0, l115, 28u32, l112)?;
            ops::i32_store(vm, 0, l115, 32u32, l114)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l106, l115, host)?;
            l116 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l117 = s_i32_0;
            ops::i32_store8(vm, 0, l117, 0u32, l94)?;
            ops::i32_store(vm, 0, l117, 4u32, l96)?;
            ops::i32_store(vm, 0, l117, 8u32, l98)?;
            ops::i32_store(vm, 0, l117, 12u32, l105)?;
            ops::i32_store(vm, 0, l117, 16u32, l116)?;
            l118 = l117;
            vm.set_mapped_i32(g_map, 0usize, l9)?;
            return Ok(l118);
        } else {
        }
    }
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_8;
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l7, 0i32, host)?;
            l119 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l119, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l120 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l121 = s_i32_0;
                    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                    ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                    l122 = l121;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l123 = s_i32_0;
                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                    ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                    l124 = l123;
                    l125 = l10;
                    s_i64_0 = ops::i64_load(vm, 0, l119, 16u32)?;
                    l126 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l127 = s_i32_0;
                    vm.memory_copy(0, 0, l127, l125, 44i32, host)?;
                    ops::i64_store(vm, 0, l127, 0u32, l126)?;
                    l128 = l127;
                    l129 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l130 = s_i32_0;
                    vm.memory_copy(0, 0, l130, l128, 44i32, host)?;
                    ops::i32_store(vm, 0, l130, 12u32, l129)?;
                    l131 = l130;
                    l132 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l133 = s_i32_0;
                    vm.memory_copy(0, 0, l133, l131, 44i32, host)?;
                    ops::i32_store(vm, 0, l133, 16u32, l132)?;
                    l134 = l133;
                    s_i32_0 = ops::i32_load(vm, 0, l119, 24u32)?;
                    l135 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store8(vm, 0, l136, 0u32, l120)?;
                    ops::i32_store(vm, 0, l136, 4u32, l122)?;
                    ops::i32_store(vm, 0, l136, 8u32, l124)?;
                    ops::i32_store(vm, 0, l136, 12u32, l134)?;
                    ops::i32_store(vm, 0, l136, 16u32, l135)?;
                    l137 = l136;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l137);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l119, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l12, s_i32_1, host)?;
            l138 = l10;
            s_i64_0 = ops::i64_load(vm, 0, l119, 16u32)?;
            l139 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l140 = s_i32_0;
            vm.memory_copy(0, 0, l140, l138, 44i32, host)?;
            ops::i64_store(vm, 0, l140, 0u32, l139)?;
            l10 = l140;
            s_i64_0 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_11: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_8;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l141 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l141, 32u32)?;
            'blk_12: {
                if ops::i64_le_u(s_i64_0, l7) != 0 {
                    break 'blk_8;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l141, 32u32)?;
            'blk_13: {
                if ops::i64_eq(s_i64_0, l13) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l142 = s_i32_1;
                            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                            ops::i32_store(vm, 0, l142, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l142, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l142, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l142, 17u32, 101i32)?;
                            ops::i32_store8(vm, 0, l142, 18u32, 115i32)?;
                            ops::i32_store8(vm, 0, l142, 19u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l142, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 12usize, l0, l10, l13, l8, host)?;
                    l143 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l143, 0u32)?;
                    'blk_16: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l144 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l145 = s_i32_0;
                            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                            ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                            l146 = l145;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l147 = s_i32_0;
                            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                            ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                            l148 = l147;
                            s_i32_0 = ops::i32_load(vm, 0, l143, 8u32)?;
                            l149 = s_i32_0;
                            l150 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                            l151 = s_i32_0;
                            vm.memory_copy(0, 0, l151, l149, 44i32, host)?;
                            ops::i32_store(vm, 0, l151, 12u32, l150)?;
                            l152 = l151;
                            l153 = l3;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                            l154 = s_i32_0;
                            vm.memory_copy(0, 0, l154, l152, 44i32, host)?;
                            ops::i32_store(vm, 0, l154, 16u32, l153)?;
                            l155 = l154;
                            s_i32_0 = ops::i32_load(vm, 0, l143, 12u32)?;
                            l156 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l157 = s_i32_0;
                            ops::i32_store8(vm, 0, l157, 0u32, l144)?;
                            ops::i32_store(vm, 0, l157, 4u32, l146)?;
                            ops::i32_store(vm, 0, l157, 8u32, l148)?;
                            ops::i32_store(vm, 0, l157, 12u32, l155)?;
                            ops::i32_store(vm, 0, l157, 16u32, l156)?;
                            l158 = l157;
                            vm.set_mapped_i32(g_map, 0usize, l9)?;
                            return Ok(l158);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l143, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l143, 8u32)?;
                    l10 = s_i32_0;
                } else {
                    break 'blk_8;
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l10, 32u32)?;
    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l159 = s_i32_5;
    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
    ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
    l160 = s_i32_6;
    ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
    ops::i32_store(vm, 0, l160, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l160, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l160, 16u32, 2334393381065944946i64)?;
    ops::i32_store8(vm, 0, l160, 24u32, 39i32)?;
    l161 = l160;
    l162 = l4;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
    l163 = s_i32_6;
    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
    ops::i32_store(vm, 0, l163, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l163, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l163, 16u32, 39i32)?;
    l164 = l163;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l165 = s_i32_6;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
    ops::i32_store(vm, 0, l165, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l165, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l165, 16u32, l161)?;
    ops::i32_store(vm, 0, l165, 20u32, l162)?;
    ops::i32_store(vm, 0, l165, 24u32, l164)?;
    s_i32_5 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l159, l165, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i32_i32_ret_i32(vm, c_map, 13usize, l0, s_i64_1, l7, l13, s_i32_4, s_i32_5, host)?;
    l166 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l166, 0u32)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l167 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
            ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
            l169 = l168;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l170 = s_i32_0;
            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
            ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
            l171 = l170;
            l172 = l10;
            l173 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l174 = s_i32_0;
            vm.memory_copy(0, 0, l174, l172, 44i32, host)?;
            ops::i32_store(vm, 0, l174, 12u32, l173)?;
            l175 = l174;
            l176 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l177 = s_i32_0;
            vm.memory_copy(0, 0, l177, l175, 44i32, host)?;
            ops::i32_store(vm, 0, l177, 16u32, l176)?;
            l178 = l177;
            s_i32_0 = ops::i32_load(vm, 0, l166, 8u32)?;
            l179 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l180 = s_i32_0;
            ops::i32_store8(vm, 0, l180, 0u32, l167)?;
            ops::i32_store(vm, 0, l180, 4u32, l169)?;
            ops::i32_store(vm, 0, l180, 8u32, l171)?;
            ops::i32_store(vm, 0, l180, 12u32, l178)?;
            ops::i32_store(vm, 0, l180, 16u32, l179)?;
            l181 = l180;
            vm.set_mapped_i32(g_map, 0usize, l9)?;
            return Ok(l181);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l182 = s_i32_0;
    l183 = l10;
    s_i32_1 = ops::i32_load(vm, 0, l166, 4u32)?;
    l184 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l185 = s_i32_1;
    ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
    ops::i32_store(vm, 0, l185, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l185, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l185, 16u32, l184)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l182, l185, host)?;
    l186 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l187 = s_i32_0;
    vm.memory_copy(0, 0, l187, l183, 44i32, host)?;
    ops::i32_store(vm, 0, l187, 8u32, l186)?;
    l10 = l187;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l188 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l12, host)?;
    l189 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l189, 4u32)?;
    'blk_18: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l190 = 0i32;
            l191 = l189;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l192 = s_i32_1;
            ops::i32_store8(vm, 0, l192, 0u32, l190)?;
            ops::i32_store(vm, 0, l192, 4u32, l191)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l188, l192, host)?;
        } else {
        }
    }
    l193 = 0i64;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_19;
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l7, 0i32, host)?;
            l194 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l194, 0u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l195 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l196 = s_i32_0;
                    ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                    ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                    l197 = l196;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l198 = s_i32_0;
                    ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
                    ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
                    l199 = l198;
                    l200 = l10;
                    s_i64_0 = ops::i64_load(vm, 0, l194, 16u32)?;
                    l201 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l202 = s_i32_0;
                    vm.memory_copy(0, 0, l202, l200, 44i32, host)?;
                    ops::i64_store(vm, 0, l202, 0u32, l201)?;
                    l203 = l202;
                    l204 = l182;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l205 = s_i32_0;
                    vm.memory_copy(0, 0, l205, l203, 44i32, host)?;
                    ops::i32_store(vm, 0, l205, 8u32, l204)?;
                    l206 = l205;
                    l207 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l208 = s_i32_0;
                    vm.memory_copy(0, 0, l208, l206, 44i32, host)?;
                    ops::i32_store(vm, 0, l208, 12u32, l207)?;
                    l209 = l208;
                    l210 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l211 = s_i32_0;
                    vm.memory_copy(0, 0, l211, l209, 44i32, host)?;
                    ops::i32_store(vm, 0, l211, 16u32, l210)?;
                    l212 = l211;
                    s_i32_0 = ops::i32_load(vm, 0, l194, 24u32)?;
                    l213 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l214 = s_i32_0;
                    ops::i32_store8(vm, 0, l214, 0u32, l195)?;
                    ops::i32_store(vm, 0, l214, 4u32, l197)?;
                    ops::i32_store(vm, 0, l214, 8u32, l199)?;
                    ops::i32_store(vm, 0, l214, 12u32, l212)?;
                    ops::i32_store(vm, 0, l214, 16u32, l213)?;
                    l215 = l214;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l215);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l194, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_22: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l216 = 0i32;
                    s_i32_1 = ops::i32_load(vm, 0, l194, 4u32)?;
                    l217 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l218 = s_i32_1;
                    ops::i32_store8(vm, 0, l218, 0u32, l216)?;
                    ops::i32_store(vm, 0, l218, 4u32, l217)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l188, l218, host)?;
                } else {
                }
            }
            l219 = l10;
            s_i64_0 = ops::i64_load(vm, 0, l194, 16u32)?;
            l220 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l221 = s_i32_0;
            vm.memory_copy(0, 0, l221, l219, 44i32, host)?;
            ops::i64_store(vm, 0, l221, 0u32, l220)?;
            l10 = l221;
            s_i64_0 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_23: {
                if ops::i64_ge_u(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_19;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l10, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l222 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l222, 32u32)?;
            'blk_24: {
                if ops::i64_le_u(s_i64_0, l7) != 0 {
                    break 'blk_19;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l222, 32u32)?;
            'blk_25: {
                if ops::i64_ne(s_i64_0, l13) != 0 {
                    l223 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l224 = s_i32_0;
                    ops::i32_store(vm, 0, l224, 0u32, ops::i32_add(l224, 16i32))?;
                    ops::i32_store(vm, 0, l224, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l224, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l224, 12u32, 1i32)?;
                    l225 = l224;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l226 = s_i32_0;
                    ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
                    ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
                    l227 = l226;
                    l228 = l10;
                    l229 = l182;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l230 = s_i32_0;
                    vm.memory_copy(0, 0, l230, l228, 44i32, host)?;
                    ops::i32_store(vm, 0, l230, 8u32, l229)?;
                    l231 = l230;
                    l232 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l233 = s_i32_0;
                    vm.memory_copy(0, 0, l233, l231, 44i32, host)?;
                    ops::i32_store(vm, 0, l233, 12u32, l232)?;
                    l234 = l233;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l235 = s_i32_0;
                    ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                    ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 42i32, host)?;
                    l236 = s_i32_1;
                    ops::i32_store(vm, 0, l236, 0u32, ops::i32_add(l236, 16i32))?;
                    ops::i32_store(vm, 0, l236, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l236, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l236, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l236, 16u32, 8386658464824651349i64)?;
                    ops::i64_store(vm, 0, l236, 24u32, 7954874742192759909i64)?;
                    ops::i64_store(vm, 0, l236, 32u32, 6998715245723410804i64)?;
                    ops::i32_store8(vm, 0, l236, 40u32, 116i32)?;
                    ops::i32_store8(vm, 0, l236, 41u32, 32i32)?;
                    l237 = l236;
                    s_i64_1 = ops::i64_load(vm, 0, l222, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l222, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l238 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 33i32, host)?;
                    l239 = s_i32_1;
                    ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                    ops::i32_store(vm, 0, l239, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l239, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l239, 16u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l239, 24u32, 2334393381065944946i64)?;
                    ops::i32_store8(vm, 0, l239, 32u32, 39i32)?;
                    l240 = l239;
                    l241 = l4;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                    l242 = s_i32_1;
                    ops::i32_store(vm, 0, l242, 0u32, ops::i32_add(l242, 16i32))?;
                    ops::i32_store(vm, 0, l242, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l242, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l242, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l242, 16u32, 7162254444798156839i64)?;
                    ops::i64_store(vm, 0, l242, 24u32, 8461260271458215284i64)?;
                    ops::i32_store8(vm, 0, l242, 32u32, 109i32)?;
                    ops::i32_store8(vm, 0, l242, 33u32, 110i32)?;
                    ops::i32_store8(vm, 0, l242, 34u32, 32i32)?;
                    l243 = l242;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l13, host)?;
                    l244 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l245 = s_i32_1;
                    ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
                    ops::i32_store(vm, 0, l245, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l245, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l245, 16u32, 41i32)?;
                    l246 = l245;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l247 = s_i32_1;
                    ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
                    ops::i32_store(vm, 0, l247, 4u32, 7i32)?;
                    ops::i32_store(vm, 0, l247, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l247, 16u32, l237)?;
                    ops::i32_store(vm, 0, l247, 20u32, l238)?;
                    ops::i32_store(vm, 0, l247, 24u32, l240)?;
                    ops::i32_store(vm, 0, l247, 28u32, l241)?;
                    ops::i32_store(vm, 0, l247, 32u32, l243)?;
                    ops::i32_store(vm, 0, l247, 36u32, l244)?;
                    ops::i32_store(vm, 0, l247, 40u32, l246)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l235, l247, host)?;
                    l248 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l249 = s_i32_0;
                    ops::i32_store8(vm, 0, l249, 0u32, l223)?;
                    ops::i32_store(vm, 0, l249, 4u32, l225)?;
                    ops::i32_store(vm, 0, l249, 8u32, l227)?;
                    ops::i32_store(vm, 0, l249, 12u32, l234)?;
                    ops::i32_store(vm, 0, l249, 16u32, l248)?;
                    l250 = l249;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l250);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l222, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l222, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l251 = s_i32_1;
                    ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
                    ops::i32_store(vm, 0, l251, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l251, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l251, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l251, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l251, 18u32, 115i32)?;
                    ops::i32_store8(vm, 0, l251, 19u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l251, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_27: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l252 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l253 = s_i32_0;
                    ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                    ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                    l254 = l253;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l255 = s_i32_0;
                    ops::i32_store(vm, 0, l255, 0u32, ops::i32_add(l255, 16i32))?;
                    ops::i32_store(vm, 0, l255, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l255, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l255, 12u32, 1i32)?;
                    l256 = l255;
                    l257 = l10;
                    l258 = l182;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l259 = s_i32_0;
                    vm.memory_copy(0, 0, l259, l257, 44i32, host)?;
                    ops::i32_store(vm, 0, l259, 8u32, l258)?;
                    l260 = l259;
                    l261 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l262 = s_i32_0;
                    vm.memory_copy(0, 0, l262, l260, 44i32, host)?;
                    ops::i32_store(vm, 0, l262, 12u32, l261)?;
                    l263 = l262;
                    l264 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l265 = s_i32_0;
                    vm.memory_copy(0, 0, l265, l263, 44i32, host)?;
                    ops::i32_store(vm, 0, l265, 16u32, l264)?;
                    l266 = l265;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l267 = s_i32_0;
                    ops::i32_store(vm, 0, l267, 0u32, ops::i32_add(l267, 16i32))?;
                    ops::i32_store(vm, 0, l267, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l267, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l267, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l268 = s_i32_1;
                    ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
                    ops::i32_store(vm, 0, l268, 4u32, 16i32)?;
                    ops::i32_store(vm, 0, l268, 8u32, 16i32)?;
                    ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l268, 16u32, 7070694796077397031i64)?;
                    ops::i64_store(vm, 0, l268, 24u32, 2338600898380656492i64)?;
                    l269 = l268;
                    s_i64_1 = ops::i64_load(vm, 0, l222, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l222, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
                    l270 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l271 = s_i32_1;
                    ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                    ops::i32_store(vm, 0, l271, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l271, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l271, 16u32, 8246126602240748832i64)?;
                    ops::i64_store(vm, 0, l271, 24u32, 7809558848685302629i64)?;
                    ops::i64_store(vm, 0, l271, 32u32, 8391722768137527404i64)?;
                    ops::i32_store8(vm, 0, l271, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l271, 41u32, 98i32)?;
                    ops::i32_store8(vm, 0, l271, 42u32, 108i32)?;
                    ops::i32_store8(vm, 0, l271, 43u32, 101i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 40i32, host)?;
                    l272 = s_i32_2;
                    ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
                    ops::i32_store(vm, 0, l272, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l272, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l272, 16u32, 7308609320817816352i64)?;
                    ops::i64_store(vm, 0, l272, 24u32, 8223694317373584494i64)?;
                    ops::i64_store(vm, 0, l272, 32u32, 2819364891623978351i64)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l271, l272, host)?;
                    l273 = s_i32_1;
                    l274 = l4;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l275 = s_i32_1;
                    ops::i32_store(vm, 0, l275, 0u32, ops::i32_add(l275, 16i32))?;
                    ops::i32_store(vm, 0, l275, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l275, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l275, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l275, 16u32, 39i32)?;
                    l276 = l275;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                    l277 = s_i32_1;
                    ops::i32_store(vm, 0, l277, 0u32, ops::i32_add(l277, 16i32))?;
                    ops::i32_store(vm, 0, l277, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l277, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l277, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l277, 16u32, l269)?;
                    ops::i32_store(vm, 0, l277, 20u32, l270)?;
                    ops::i32_store(vm, 0, l277, 24u32, l273)?;
                    ops::i32_store(vm, 0, l277, 28u32, l274)?;
                    ops::i32_store(vm, 0, l277, 32u32, l276)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l267, l277, host)?;
                    l278 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l279 = s_i32_0;
                    ops::i32_store8(vm, 0, l279, 0u32, l252)?;
                    ops::i32_store(vm, 0, l279, 4u32, l254)?;
                    ops::i32_store(vm, 0, l279, 8u32, l256)?;
                    ops::i32_store(vm, 0, l279, 12u32, l266)?;
                    ops::i32_store(vm, 0, l279, 16u32, l278)?;
                    l280 = l279;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l280);
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l193, 1i64, host)?;
            l193 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l0, l10, l8, host)?;
            l281 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l281, 0u32)?;
            'blk_28: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l282 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l283 = s_i32_0;
                    ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
                    ops::i32_store(vm, 0, l283, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l283, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
                    l284 = l283;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l285 = s_i32_0;
                    ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
                    ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
                    l286 = l285;
                    s_i32_0 = ops::i32_load(vm, 0, l281, 8u32)?;
                    l287 = s_i32_0;
                    l288 = l182;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l289 = s_i32_0;
                    vm.memory_copy(0, 0, l289, l287, 44i32, host)?;
                    ops::i32_store(vm, 0, l289, 8u32, l288)?;
                    l290 = l289;
                    l291 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l292 = s_i32_0;
                    vm.memory_copy(0, 0, l292, l290, 44i32, host)?;
                    ops::i32_store(vm, 0, l292, 12u32, l291)?;
                    l293 = l292;
                    l294 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                    l295 = s_i32_0;
                    vm.memory_copy(0, 0, l295, l293, 44i32, host)?;
                    ops::i32_store(vm, 0, l295, 16u32, l294)?;
                    l296 = l295;
                    s_i32_0 = ops::i32_load(vm, 0, l281, 12u32)?;
                    l297 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l298 = s_i32_0;
                    ops::i32_store8(vm, 0, l298, 0u32, l282)?;
                    ops::i32_store(vm, 0, l298, 4u32, l284)?;
                    ops::i32_store(vm, 0, l298, 8u32, l286)?;
                    ops::i32_store(vm, 0, l298, 12u32, l296)?;
                    ops::i32_store(vm, 0, l298, 16u32, l297)?;
                    l299 = l298;
                    vm.set_mapped_i32(g_map, 0usize, l9)?;
                    return Ok(l299);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l281, 4u32)?;
            l300 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l300, host)?;
            l301 = s_i32_1;
            l302 = l300;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l303 = s_i32_1;
            ops::i32_store8(vm, 0, l303, 0u32, l301)?;
            ops::i32_store(vm, 0, l303, 4u32, l302)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l188, l303, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l281, 8u32)?;
            l10 = s_i32_0;
            continue 'blk_20;
            break 'blk_20;
        }
    }
    l304 = l10;
    l305 = l182;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l306 = s_i32_0;
    vm.memory_copy(0, 0, l306, l304, 44i32, host)?;
    ops::i32_store(vm, 0, l306, 8u32, l305)?;
    l307 = l306;
    l308 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l309 = s_i32_0;
    vm.memory_copy(0, 0, l309, l307, 44i32, host)?;
    ops::i32_store(vm, 0, l309, 12u32, l308)?;
    l310 = l309;
    l311 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
    l312 = s_i32_0;
    vm.memory_copy(0, 0, l312, l310, 44i32, host)?;
    ops::i32_store(vm, 0, l312, 16u32, l311)?;
    l10 = l312;
    'blk_29: {
        if ops::i64_eq(l193, 0i64) != 0 {
            l313 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l314 = s_i32_0;
            ops::i32_store(vm, 0, l314, 0u32, ops::i32_add(l314, 16i32))?;
            ops::i32_store(vm, 0, l314, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l314, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l314, 12u32, 1i32)?;
            l315 = l314;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l316 = s_i32_0;
            ops::i32_store(vm, 0, l316, 0u32, ops::i32_add(l316, 16i32))?;
            ops::i32_store(vm, 0, l316, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l316, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l316, 12u32, 1i32)?;
            l317 = l316;
            l318 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l319 = s_i32_0;
            ops::i32_store(vm, 0, l319, 0u32, ops::i32_add(l319, 16i32))?;
            ops::i32_store(vm, 0, l319, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l319, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l319, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 25i32, host)?;
            l320 = s_i32_1;
            ops::i32_store(vm, 0, l320, 0u32, ops::i32_add(l320, 16i32))?;
            ops::i32_store(vm, 0, l320, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l320, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l320, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l320, 16u32, 2334393381065944914i64)?;
            ops::i32_store8(vm, 0, l320, 24u32, 39i32)?;
            l321 = l320;
            l322 = l4;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
            l323 = s_i32_1;
            ops::i32_store(vm, 0, l323, 0u32, ops::i32_add(l323, 16i32))?;
            ops::i32_store(vm, 0, l323, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l323, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l323, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l323, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l323, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l323, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l323, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l323, 20u32, 32i32)?;
            l324 = l323;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
            l325 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 40i32, host)?;
            l326 = s_i32_1;
            ops::i32_store(vm, 0, l326, 0u32, ops::i32_add(l326, 16i32))?;
            ops::i32_store(vm, 0, l326, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l326, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l326, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l326, 16u32, 7310511115457357856i64)?;
            ops::i64_store(vm, 0, l326, 24u32, 8389765627369714803i64)?;
            ops::i64_store(vm, 0, l326, 32u32, 2317510100847386994i64)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 38i32, host)?;
            l327 = s_i32_2;
            ops::i32_store(vm, 0, l327, 0u32, ops::i32_add(l327, 16i32))?;
            ops::i32_store(vm, 0, l327, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l327, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l327, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l327, 16u32, 7070773933753267554i64)?;
            ops::i64_store(vm, 0, l327, 24u32, 8386112018955461743i64)?;
            ops::i32_store8(vm, 0, l327, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l327, 33u32, 109i32)?;
            ops::i32_store8(vm, 0, l327, 34u32, 101i32)?;
            ops::i32_store8(vm, 0, l327, 35u32, 110i32)?;
            ops::i32_store8(vm, 0, l327, 36u32, 116i32)?;
            ops::i32_store8(vm, 0, l327, 37u32, 115i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l326, l327, host)?;
            l328 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
            l329 = s_i32_1;
            ops::i32_store(vm, 0, l329, 0u32, ops::i32_add(l329, 16i32))?;
            ops::i32_store(vm, 0, l329, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l329, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l329, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l329, 16u32, l321)?;
            ops::i32_store(vm, 0, l329, 20u32, l322)?;
            ops::i32_store(vm, 0, l329, 24u32, l324)?;
            ops::i32_store(vm, 0, l329, 28u32, l325)?;
            ops::i32_store(vm, 0, l329, 32u32, l328)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l319, l329, host)?;
            l330 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l331 = s_i32_0;
            ops::i32_store8(vm, 0, l331, 0u32, l313)?;
            ops::i32_store(vm, 0, l331, 4u32, l315)?;
            ops::i32_store(vm, 0, l331, 8u32, l317)?;
            ops::i32_store(vm, 0, l331, 12u32, l318)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l331, 16u32, l330)?;
            l332 = l331;
            vm.set_mapped_i32(g_map, 0usize, l9)?;
            return Ok(l332);
        } else {
        }
    }
    l333 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l11, host)?;
    l334 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l188, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, s_i32_0, host)?;
    l335 = s_i32_0;
    l336 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l337 = s_i32_0;
    ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
    ops::i32_store(vm, 0, l337, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l337, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
    l338 = l337;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l339 = s_i32_0;
    ops::i32_store8(vm, 0, l339, 0u32, l333)?;
    ops::i32_store(vm, 0, l339, 4u32, l334)?;
    ops::i32_store(vm, 0, l339, 8u32, l335)?;
    ops::i32_store(vm, 0, l339, 12u32, l336)?;
    ops::i32_store(vm, 0, l339, 16u32, l338)?;
    l340 = l339;
    vm.set_mapped_i32(g_map, 0usize, l9)?;
    return Ok(l340);
    }

    #[inline(never)]
    pub fn f_97201e007dae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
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
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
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
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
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
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l1, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, s_i64_1, s_i32_2, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            l12 = l1;
            s_i64_0 = ops::i64_load(vm, 0, l8, 32u32)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l14 = s_i32_0;
            vm.memory_copy(0, 0, l14, l12, 44i32, host)?;
            ops::i64_store(vm, 0, l14, 0u32, l13)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l8, 40u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l9)?;
            ops::i32_store(vm, 0, l17, 4u32, l11)?;
            ops::i32_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 12u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 12u32)?;
    l21 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
    l22 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 24u32)?;
    l23 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 32u32)?;
    l24 = s_i64_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l24, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
    l25 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 8i64, host)?;
    l26 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 8i64, host)?;
    l27 = s_i32_0;
    l28 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l24, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l24, host)?;
            l29 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l29, 24u32)?;
            'blk_4: {
                if ops::i64_ne(s_i64_0, l25) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l29, 32u32)?;
                    'blk_5: {
                        if ops::i64_eq(s_i64_0, l26) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l29, 24u32)?;
                            l25 = s_i64_0;
                        } else {
                            break 'blk_2;
                        }
                    }
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 32u32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l30 = s_i32_3;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 7598827592797417071i64)?;
            ops::i64_store(vm, 0, l30, 24u32, 7306071583668331886i64)?;
            ops::i32_store8(vm, 0, l30, 32u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 9usize, l0, l24, s_i32_2, l30, host)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    l35 = l1;
                    s_i64_0 = ops::i64_load(vm, 0, l31, 32u32)?;
                    l36 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l37 = s_i32_0;
                    vm.memory_copy(0, 0, l37, l35, 44i32, host)?;
                    ops::i64_store(vm, 0, l37, 0u32, l36)?;
                    l38 = l37;
                    s_i32_0 = ops::i32_load(vm, 0, l31, 40u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l32)?;
                    ops::i32_store(vm, 0, l40, 4u32, l34)?;
                    ops::i32_store(vm, 0, l40, 8u32, l38)?;
                    ops::i32_store(vm, 0, l40, 12u32, l39)?;
                    l41 = l40;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l41);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
            l42 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l31, 8u32)?;
            l43 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l44 = s_i32_1;
            ops::i32_store(vm, 0, l44, 0u32, l42)?;
            ops::i32_store(vm, 0, l44, 4u32, l43)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l27, l44, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l28, 1i64, host)?;
            l28 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l31, 32u32)?;
            l24 = s_i64_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l24, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            l25 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l27, host)?;
    l45 = s_i32_0;
    'blk_9: {
        if l21 != 0 {
            'blk_10: {
                if ops::i64_eq(l28, 0i64) != 0 {
                    l46 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    l48 = l47;
                    l49 = l1;
                    l50 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l51 = s_i32_0;
                    vm.memory_copy(0, 0, l51, l49, 44i32, host)?;
                    ops::i64_store(vm, 0, l51, 0u32, l50)?;
                    l52 = l51;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l54 = s_i32_1;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 16i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 16i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l54, 16u32, 8223706443442121811i64)?;
                    ops::i64_store(vm, 0, l54, 24u32, 2819364891623978351i64)?;
                    l55 = l54;
                    l56 = l20;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
                    l57 = s_i32_1;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l57, 16u32, 58i32)?;
                    ops::i32_store8(vm, 0, l57, 17u32, 39i32)?;
                    ops::i32_store8(vm, 0, l57, 18u32, 32i32)?;
                    ops::i32_store8(vm, 0, l57, 19u32, 97i32)?;
                    ops::i32_store8(vm, 0, l57, 20u32, 116i32)?;
                    ops::i32_store8(vm, 0, l57, 21u32, 32i32)?;
                    l58 = l57;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l22, l23, host)?;
                    l59 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l60 = s_i32_1;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l60, 16u32, 7306000180027157792i64)?;
                    ops::i64_store(vm, 0, l60, 24u32, 2333181702037400675i64)?;
                    ops::i64_store(vm, 0, l60, 32u32, 7793233330051115366i64)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
                    l61 = s_i32_2;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l61, 16u32, 3404234579737066543i64)?;
                    ops::i64_store(vm, 0, l61, 24u32, 2316889138653130300i64)?;
                    ops::i64_store(vm, 0, l61, 32u32, 8241992077759703404i64)?;
                    ops::i32_store8(vm, 0, l61, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l61, 41u32, 109i32)?;
                    ops::i32_store8(vm, 0, l61, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l61, 43u32, 116i32)?;
                    ops::i32_store8(vm, 0, l61, 44u32, 101i32)?;
                    ops::i32_store8(vm, 0, l61, 45u32, 114i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l60, l61, host)?;
                    l62 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l63 = s_i32_1;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l63, 16u32, l55)?;
                    ops::i32_store(vm, 0, l63, 20u32, l56)?;
                    ops::i32_store(vm, 0, l63, 24u32, l58)?;
                    ops::i32_store(vm, 0, l63, 28u32, l59)?;
                    ops::i32_store(vm, 0, l63, 32u32, l62)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l53, l63, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store8(vm, 0, l65, 0u32, l46)?;
                    ops::i32_store(vm, 0, l65, 4u32, l48)?;
                    ops::i32_store(vm, 0, l65, 8u32, l52)?;
                    ops::i32_store(vm, 0, l65, 12u32, l64)?;
                    l66 = l65;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l66);
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l28, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l45, s_i64_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
            l67 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l68 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    l71 = l1;
                    vm.deduct_1(host)?;
                    l72 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l73 = s_i32_0;
                    vm.memory_copy(0, 0, l73, l71, 44i32, host)?;
                    ops::i64_store(vm, 0, l73, 0u32, l72)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l76 = s_i32_1;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 16i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 16i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l76, 16u32, 8223706443442121811i64)?;
                    ops::i64_store(vm, 0, l76, 24u32, 2819364891623978351i64)?;
                    l77 = l76;
                    l78 = l20;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
                    l79 = s_i32_1;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l79, 16u32, 58i32)?;
                    ops::i32_store8(vm, 0, l79, 17u32, 39i32)?;
                    ops::i32_store8(vm, 0, l79, 18u32, 32i32)?;
                    ops::i32_store8(vm, 0, l79, 19u32, 97i32)?;
                    ops::i32_store8(vm, 0, l79, 20u32, 116i32)?;
                    ops::i32_store8(vm, 0, l79, 21u32, 32i32)?;
                    l80 = l79;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l22, l23, host)?;
                    l81 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l82 = s_i32_1;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l82, 16u32, 7306000180027157792i64)?;
                    ops::i64_store(vm, 0, l82, 24u32, 2333181702037400675i64)?;
                    ops::i64_store(vm, 0, l82, 32u32, 7793233330051115366i64)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
                    l83 = s_i32_2;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l83, 16u32, 3404234579737066543i64)?;
                    ops::i64_store(vm, 0, l83, 24u32, 2316889138653130300i64)?;
                    ops::i64_store(vm, 0, l83, 32u32, 8241992077759703404i64)?;
                    ops::i32_store8(vm, 0, l83, 40u32, 97i32)?;
                    ops::i32_store8(vm, 0, l83, 41u32, 109i32)?;
                    ops::i32_store8(vm, 0, l83, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l83, 43u32, 116i32)?;
                    ops::i32_store8(vm, 0, l83, 44u32, 101i32)?;
                    ops::i32_store8(vm, 0, l83, 45u32, 114i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l82, l83, host)?;
                    l84 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l85 = s_i32_1;
                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                    ops::i32_store(vm, 0, l85, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l85, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l85, 16u32, l77)?;
                    ops::i32_store(vm, 0, l85, 20u32, l78)?;
                    ops::i32_store(vm, 0, l85, 24u32, l80)?;
                    ops::i32_store(vm, 0, l85, 28u32, l81)?;
                    ops::i32_store(vm, 0, l85, 32u32, l84)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l75, l85, host)?;
                    l86 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store8(vm, 0, l87, 0u32, l68)?;
                    ops::i32_store(vm, 0, l87, 4u32, l70)?;
                    ops::i32_store(vm, 0, l87, 8u32, l74)?;
                    ops::i32_store(vm, 0, l87, 12u32, l86)?;
                    l88 = l87;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l88);
                } else {
                }
            }
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 16usize, l28, 6i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, 2i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
    l89 = s_i32_0;
    l90 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l90, l28)) != 0 {
                break 'blk_12;
            }
            'blk_14: {
                if l21 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l90, 1i64, host)?;
                    s_i32_0 = ops::i64_eq(s_i64_0, l28);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l89, s_i32_1, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l45, l90, host)?;
            l91 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l89, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l91, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l89, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l91, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l89, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l90, 1i64, host)?;
            l90 = s_i64_0;
            continue 'blk_13;
            break 'blk_13;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l19, host)?;
    l92 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
    l93 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l94 = s_i32_0;
    l96 = l1;
    l97 = l24;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l98 = s_i32_0;
    vm.memory_copy(0, 0, l98, l96, 44i32, host)?;
    ops::i64_store(vm, 0, l98, 0u32, l97)?;
    l99 = l98;
    l100 = l28;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l101 = s_i32_1;
    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
    ops::i32_store(vm, 0, l101, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l101, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l101, 16u32, l100)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l93, l101, host)?;
    l102 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l103 = s_i32_0;
    vm.memory_copy(0, 0, l103, l99, 44i32, host)?;
    ops::i32_store(vm, 0, l103, 12u32, l102)?;
    l104 = l103;
    l105 = l21;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l106 = s_i32_1;
    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
    ops::i32_store(vm, 0, l106, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l106, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l106, 16u32, l105)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l94, l106, host)?;
    l107 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l108 = s_i32_0;
    vm.memory_copy(0, 0, l108, l104, 44i32, host)?;
    ops::i32_store(vm, 0, l108, 16u32, l107)?;
    l95 = l108;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
    l109 = l110;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
    l111 = l112;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_16: {
        if ops::i64_lt_u(l24, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l24, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l113 = l95;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l24, 1i64, host)?;
            l114 = s_i64_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l115 = s_i32_1;
            vm.memory_copy(0, 0, l115, l113, 44i32, host)?;
            ops::i64_store(vm, 0, l115, 0u32, l114)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 22usize, l0, l115, l92, host)?;
            l116 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l116, 0u32)?;
            'blk_18: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l117 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                    l119 = l118;
                    s_i32_0 = ops::i32_load(vm, 0, l116, 8u32)?;
                    l120 = s_i32_0;
                    l121 = l93;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l122 = s_i32_0;
                    vm.memory_copy(0, 0, l122, l120, 44i32, host)?;
                    ops::i32_store(vm, 0, l122, 12u32, l121)?;
                    l123 = l122;
                    l124 = l94;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l125 = s_i32_0;
                    vm.memory_copy(0, 0, l125, l123, 44i32, host)?;
                    ops::i32_store(vm, 0, l125, 16u32, l124)?;
                    l126 = l125;
                    s_i32_0 = ops::i32_load(vm, 0, l116, 12u32)?;
                    l127 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store8(vm, 0, l128, 0u32, l117)?;
                    ops::i32_store(vm, 0, l128, 4u32, l119)?;
                    ops::i32_store(vm, 0, l128, 8u32, l126)?;
                    ops::i32_store(vm, 0, l128, 12u32, l127)?;
                    l129 = l128;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l129);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l116, 8u32)?;
            l130 = s_i32_0;
            l131 = l93;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l132 = s_i32_0;
            vm.memory_copy(0, 0, l132, l130, 44i32, host)?;
            ops::i32_store(vm, 0, l132, 12u32, l131)?;
            l133 = l132;
            l134 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l135 = s_i32_0;
            vm.memory_copy(0, 0, l135, l133, 44i32, host)?;
            ops::i32_store(vm, 0, l135, 16u32, l134)?;
            l95 = l135;
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 28u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l95, 0u32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l136 = s_i32_2;
                    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l137 = s_i32_3;
                    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                    ops::i32_store(vm, 0, l137, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l137, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l137, 16u32, 8007510562770547809i64)?;
                    ops::i64_store(vm, 0, l137, 24u32, 7308895159698661478i64)?;
                    ops::i64_store(vm, 0, l137, 32u32, 7308895194176254496i64)?;
                    ops::i32_store8(vm, 0, l137, 40u32, 32i32)?;
                    ops::i32_store8(vm, 0, l137, 41u32, 39i32)?;
                    l138 = l137;
                    l139 = l20;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
                    l140 = s_i32_3;
                    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                    ops::i32_store(vm, 0, l140, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l140, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l140, 16u32, 39i32)?;
                    l141 = l140;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l142 = s_i32_3;
                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                    ops::i32_store(vm, 0, l142, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l142, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l142, 16u32, l138)?;
                    ops::i32_store(vm, 0, l142, 20u32, l139)?;
                    ops::i32_store(vm, 0, l142, 24u32, l141)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l136, l142, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l0, s_i64_1, s_i32_2, host)?;
                    l143 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l143, 0u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l144 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l145 = s_i32_0;
                            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                            ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                            l146 = l145;
                            l147 = l95;
                            s_i64_0 = ops::i64_load(vm, 0, l143, 24u32)?;
                            l148 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l149 = s_i32_0;
                            vm.memory_copy(0, 0, l149, l147, 44i32, host)?;
                            ops::i64_store(vm, 0, l149, 0u32, l148)?;
                            l150 = l149;
                            s_i32_0 = ops::i32_load(vm, 0, l143, 32u32)?;
                            l151 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l152 = s_i32_0;
                            ops::i32_store8(vm, 0, l152, 0u32, l144)?;
                            ops::i32_store(vm, 0, l152, 4u32, l146)?;
                            ops::i32_store(vm, 0, l152, 8u32, l150)?;
                            ops::i32_store(vm, 0, l152, 12u32, l151)?;
                            l153 = l152;
                            vm.set_mapped_i32(g_map, 0usize, l7)?;
                            return Ok(l153);
                        } else {
                        }
                    }
                    l154 = l95;
                    s_i64_0 = ops::i64_load(vm, 0, l143, 24u32)?;
                    l155 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l156 = s_i32_0;
                    vm.memory_copy(0, 0, l156, l154, 44i32, host)?;
                    ops::i64_store(vm, 0, l156, 0u32, l155)?;
                    l95 = l156;
                } else {
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 24usize, l0, l95, l93, l94, l20, l22, l23, l6, l92, host)?;
            l157 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l157, 0u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l158 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l159 = s_i32_0;
                    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                    ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                    l160 = l159;
                    s_i32_0 = ops::i32_load(vm, 0, l157, 12u32)?;
                    l161 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l157, 16u32)?;
                    l162 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l163 = s_i32_0;
                    ops::i32_store8(vm, 0, l163, 0u32, l158)?;
                    ops::i32_store(vm, 0, l163, 4u32, l160)?;
                    ops::i32_store(vm, 0, l163, 8u32, l161)?;
                    ops::i32_store(vm, 0, l163, 12u32, l162)?;
                    l164 = l163;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l164);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l157, 4u32)?;
            l109 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l157, 8u32)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l157, 12u32)?;
            l95 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l89, host)?;
    l165 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l165, 4u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l109, 4u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l111, 4u32)?;
    s_i64_4 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_4), 12i64, host)?;
    s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_3), s_i64_4, host)?;
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_2), s_i64_3, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_1), s_i64_2, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
    l166 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l166, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l166, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l166, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l3, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l166, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l166, l19, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l166, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l166, l165, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
    'blk_22: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l166, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l166, l109, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l166, s_i32_1, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l166, l111, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l166, s_i32_1, host)?;
    l167 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l166, host)?;
    l168 = s_i32_0;
    l169 = l95;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l170 = s_i32_0;
    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
    l171 = l170;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l172 = s_i32_0;
    ops::i32_store8(vm, 0, l172, 0u32, l167)?;
    ops::i32_store(vm, 0, l172, 4u32, l168)?;
    ops::i32_store(vm, 0, l172, 8u32, l169)?;
    ops::i32_store(vm, 0, l172, 12u32, l171)?;
    l173 = l172;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l173);
    }

    #[inline(never)]
    pub fn f_e90666034e45(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, p4: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    l6 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = l3;
            l11 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 7234316346693023813i64)?;
            ops::i32_store8(vm, 0, l13, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l13, 25u32, 39i32)?;
            l14 = l13;
            l15 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l16, 16u32, 4196903423216335904i64)?;
            ops::i64_store(vm, 0, l16, 24u32, 8243105062447489063i64)?;
            ops::i32_store8(vm, 0, l16, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l16, 33u32, 97i32)?;
            ops::i32_store8(vm, 0, l16, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l16, 35u32, 32i32)?;
            l17 = l16;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
            l18 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l19, 16u32, l14)?;
            ops::i32_store(vm, 0, l19, 20u32, l15)?;
            ops::i32_store(vm, 0, l19, 24u32, l17)?;
            ops::i32_store(vm, 0, l19, 28u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l7)?;
            ops::i32_store(vm, 0, l21, 4u32, l9)?;
            ops::i64_store(vm, 0, l21, 8u32, l10)?;
            ops::i64_store(vm, 0, l21, 16u32, l11)?;
            ops::i32_store(vm, 0, l21, 24u32, l20)?;
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l6, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i64_0 = ops::i64_load(vm, 0, l23, 24u32)?;
            l27 = s_i64_0;
            l28 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
            l30 = s_i32_1;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l30, 16u32, 7234316346693023813i64)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l30, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l30, 25u32, 39i32)?;
            l31 = l30;
            l32 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 4196903423216335904i64)?;
            ops::i64_store(vm, 0, l33, 24u32, 8243105062447489063i64)?;
            ops::i32_store8(vm, 0, l33, 32u32, 32i32)?;
            ops::i32_store8(vm, 0, l33, 33u32, 97i32)?;
            ops::i32_store8(vm, 0, l33, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l33, 35u32, 32i32)?;
            l34 = l33;
            s_i64_1 = ops::i64_load(vm, 0, l23, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l23, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l35 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l36 = s_i32_1;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 16u32, l31)?;
            ops::i32_store(vm, 0, l36, 20u32, l32)?;
            ops::i32_store(vm, 0, l36, 24u32, l34)?;
            ops::i32_store(vm, 0, l36, 28u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l29, l36, host)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l24)?;
            ops::i32_store(vm, 0, l38, 4u32, l26)?;
            ops::i64_store(vm, 0, l38, 8u32, l27)?;
            ops::i64_store(vm, 0, l38, 16u32, l28)?;
            ops::i32_store(vm, 0, l38, 24u32, l37)?;
            l39 = l38;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l39);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    l40 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l41 = s_i32_1;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l41, 16u32, 58i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l40, l41, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i64_0 = ops::i64_load(vm, 0, l23, 24u32)?;
            l46 = s_i64_0;
            l47 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
            l49 = s_i32_1;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l49, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l49, 24u32, 8387498146749097760i64)?;
            ops::i32_store8(vm, 0, l49, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l49, 33u32, 114i32)?;
            ops::i32_store8(vm, 0, l49, 34u32, 32i32)?;
            l50 = l49;
            l51 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l52 = s_i32_1;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l52, 16u32, 7379557481919572256i64)?;
            ops::i32_store8(vm, 0, l52, 24u32, 105i32)?;
            ops::i32_store8(vm, 0, l52, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l52, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l52, 27u32, 32i32)?;
            ops::i32_store8(vm, 0, l52, 28u32, 39i32)?;
            l53 = l52;
            l54 = l40;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l55 = s_i32_1;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l55, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l55, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l55, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l55, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l55, 20u32, 32i32)?;
            l56 = l55;
            s_i64_1 = ops::i64_load(vm, 0, l23, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l23, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
            l57 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l58 = s_i32_1;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l58, 16u32, 2334399978102269984i64)?;
            ops::i32_store8(vm, 0, l58, 24u32, 39i32)?;
            l59 = l58;
            l60 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l61 = s_i32_1;
            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
            ops::i32_store(vm, 0, l61, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l61, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l61, 16u32, 32i32)?;
            l62 = l61;
            l63 = l40;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l64 = s_i32_1;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l64, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l64, 17u32, 39i32)?;
            ops::i32_store8(vm, 0, l64, 18u32, 41i32)?;
            l65 = l64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 60i32, host)?;
            l66 = s_i32_1;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l66, 16u32, l50)?;
            ops::i32_store(vm, 0, l66, 20u32, l51)?;
            ops::i32_store(vm, 0, l66, 24u32, l53)?;
            ops::i32_store(vm, 0, l66, 28u32, l54)?;
            ops::i32_store(vm, 0, l66, 32u32, l56)?;
            ops::i32_store(vm, 0, l66, 36u32, l57)?;
            ops::i32_store(vm, 0, l66, 40u32, l59)?;
            ops::i32_store(vm, 0, l66, 44u32, l60)?;
            ops::i32_store(vm, 0, l66, 48u32, l62)?;
            ops::i32_store(vm, 0, l66, 52u32, l63)?;
            ops::i32_store(vm, 0, l66, 56u32, l65)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l48, l66, host)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l68 = s_i32_0;
            ops::i32_store8(vm, 0, l68, 0u32, l43)?;
            ops::i32_store(vm, 0, l68, 4u32, l45)?;
            ops::i64_store(vm, 0, l68, 8u32, l46)?;
            ops::i64_store(vm, 0, l68, 16u32, l47)?;
            ops::i32_store(vm, 0, l68, 24u32, l67)?;
            l69 = l68;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l69);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
    l70 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l23, 24u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l23, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l70, s_i64_1, s_i64_2, l2, host)?;
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
    'blk_4: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l72 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            s_i64_0 = ops::i64_load(vm, 0, l23, 24u32)?;
            l75 = s_i64_0;
            l76 = l6;
            l77 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l78 = s_i32_0;
            ops::i32_store8(vm, 0, l78, 0u32, l72)?;
            ops::i32_store(vm, 0, l78, 4u32, l74)?;
            ops::i64_store(vm, 0, l78, 8u32, l75)?;
            ops::i64_store(vm, 0, l78, 16u32, l76)?;
            ops::i32_store(vm, 0, l78, 24u32, l77)?;
            l79 = l78;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l79);
        } else {
        }
    }
    l80 = 1i32;
    l81 = l70;
    s_i64_0 = ops::i64_load(vm, 0, l23, 24u32)?;
    l82 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l6, 1i64, host)?;
    l83 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l84 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
    ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
    l85 = l84;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l86 = s_i32_0;
    ops::i32_store8(vm, 0, l86, 0u32, l80)?;
    ops::i32_store(vm, 0, l86, 4u32, l81)?;
    ops::i64_store(vm, 0, l86, 8u32, l82)?;
    ops::i64_store(vm, 0, l86, 16u32, l83)?;
    ops::i32_store(vm, 0, l86, 24u32, l85)?;
    l87 = l86;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l87);
    }

    #[inline(never)]
    pub fn f_15e58dbbd071(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i64, p9: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i64 = p8;
    let mut l9: i64 = p9;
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
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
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
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l10 = s_i32_0;
    'blk_1: {
        if l3 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l11, 16u32, 116i32)?;
            ops::i32_store8(vm, 0, l11, 17u32, 121i32)?;
            ops::i32_store8(vm, 0, l11, 18u32, 112i32)?;
            ops::i32_store8(vm, 0, l11, 19u32, 101i32)?;
            s_i32_0 = l11;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l12, 16u32, 98i32)?;
            ops::i32_store8(vm, 0, l12, 17u32, 114i32)?;
            ops::i32_store8(vm, 0, l12, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l12, 19u32, 110i32)?;
            ops::i32_store8(vm, 0, l12, 20u32, 100i32)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l15 = s_i32_1;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l15, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l15, 17u32, 102i32)?;
    ops::i32_store8(vm, 0, l15, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l15, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l15, 20u32, 114i32)?;
    ops::i32_store8(vm, 0, l15, 21u32, 32i32)?;
    ops::i32_store8(vm, 0, l15, 22u32, 39i32)?;
    l16 = l15;
    l17 = l13;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l18 = s_i32_1;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 39i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 32i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l18, 19u32, 116i32)?;
    ops::i32_store8(vm, 0, l18, 20u32, 32i32)?;
    l19 = l18;
    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l8, l9, host)?;
    l20 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l21 = s_i32_1;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l21, 16u32, l16)?;
    ops::i32_store(vm, 0, l21, 20u32, l17)?;
    ops::i32_store(vm, 0, l21, 24u32, l19)?;
    ops::i32_store(vm, 0, l21, 28u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, l21, host)?;
    l22 = s_i32_0;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l0, s_i64_1, l7, l22, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i64_0 = ops::i64_load(vm, 0, l23, 32u32)?;
            l27 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 40u32)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l24)?;
            ops::i32_store(vm, 0, l29, 4u32, l26)?;
            ops::i64_store(vm, 0, l29, 8u32, l27)?;
            ops::i32_store(vm, 0, l29, 16u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l10)?;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
    l31 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l23, 16u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l23, 24u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 6usize, l31, s_i64_1, s_i64_2, l13, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    'blk_3: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i64_0 = ops::i64_load(vm, 0, l23, 32u32)?;
            l36 = s_i64_0;
            l37 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l33)?;
            ops::i32_store(vm, 0, l38, 4u32, l35)?;
            ops::i64_store(vm, 0, l38, 8u32, l36)?;
            ops::i32_store(vm, 0, l38, 16u32, l37)?;
            l39 = l38;
            vm.set_mapped_i32(g_map, 0usize, l10)?;
            return Ok(l39);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l23, 32u32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l40 = s_i32_2;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l41 = s_i32_3;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l41, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l41, 17u32, 102i32)?;
    ops::i32_store8(vm, 0, l41, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l41, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l41, 20u32, 114i32)?;
    ops::i32_store8(vm, 0, l41, 21u32, 32i32)?;
    ops::i32_store8(vm, 0, l41, 22u32, 39i32)?;
    l42 = l41;
    l43 = l13;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
    l44 = s_i32_3;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l44, 16u32, 8241987967223341095i64)?;
    ops::i32_store8(vm, 0, l44, 24u32, 97i32)?;
    ops::i32_store8(vm, 0, l44, 25u32, 116i32)?;
    ops::i32_store8(vm, 0, l44, 26u32, 105i32)?;
    ops::i32_store8(vm, 0, l44, 27u32, 111i32)?;
    ops::i32_store8(vm, 0, l44, 28u32, 110i32)?;
    l45 = l44;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l46 = s_i32_3;
    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
    ops::i32_store(vm, 0, l46, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l46, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l46, 16u32, l42)?;
    ops::i32_store(vm, 0, l46, 20u32, l43)?;
    ops::i32_store(vm, 0, l46, 24u32, l45)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l40, l46, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, s_i64_1, s_i32_2, host)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i64_0 = ops::i64_load(vm, 0, l47, 24u32)?;
            l51 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 32u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l53 = s_i32_0;
            ops::i32_store8(vm, 0, l53, 0u32, l48)?;
            ops::i32_store(vm, 0, l53, 4u32, l50)?;
            ops::i64_store(vm, 0, l53, 8u32, l51)?;
            ops::i32_store(vm, 0, l53, 16u32, l52)?;
            l54 = l53;
            vm.set_mapped_i32(g_map, 0usize, l10)?;
            return Ok(l54);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l55, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_1), 10i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
    l56 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l56, l6, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l56, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l56, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l56, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, l5, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l56, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l56, l55, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l31, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l56, s_i32_1, host)?;
    l57 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l56, host)?;
    l58 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l47, 24u32)?;
    l59 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    l61 = l60;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l62 = s_i32_0;
    ops::i32_store8(vm, 0, l62, 0u32, l57)?;
    ops::i32_store(vm, 0, l62, 4u32, l58)?;
    ops::i64_store(vm, 0, l62, 8u32, l59)?;
    ops::i32_store(vm, 0, l62, 16u32, l61)?;
    l63 = l62;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l10)?;
    return Ok(l63);
    }

    #[inline(never)]
    pub fn f_de4647157709(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i64, p4: i32, p5: i64, p6: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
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
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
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
    let mut l63: i64 = 0i64;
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
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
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
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, 0i64, 0i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
            l12 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l9)?;
            ops::i32_store(vm, 0, l14, 4u32, l11)?;
            ops::i64_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 16u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l15);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
    l16 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_lt_u(l16, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
            l17 = s_i32_0;
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            l21 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 45i32, host)?;
            l23 = s_i32_1;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 29i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 29i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 6998637239414580325i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 8391093551033054310i64)?;
            ops::i32_store8(vm, 0, l23, 40u32, 114i32)?;
            ops::i32_store8(vm, 0, l23, 41u32, 117i32)?;
            ops::i32_store8(vm, 0, l23, 42u32, 99i32)?;
            ops::i32_store8(vm, 0, l23, 43u32, 116i32)?;
            ops::i32_store8(vm, 0, l23, 44u32, 32i32)?;
            l24 = l23;
            l25 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l26, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l26, 17u32, 39i32)?;
            ops::i32_store8(vm, 0, l26, 18u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 19u32, 97i32)?;
            ops::i32_store8(vm, 0, l26, 20u32, 116i32)?;
            ops::i32_store8(vm, 0, l26, 21u32, 32i32)?;
            l27 = l26;
            s_i64_1 = ops::i64_load(vm, 0, l17, 24u32)?;
            s_i64_2 = ops::i64_load(vm, 0, l17, 32u32)?;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, s_i64_1, s_i64_2, host)?;
            l28 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l29, 16u32, l24)?;
            ops::i32_store(vm, 0, l29, 20u32, l25)?;
            ops::i32_store(vm, 0, l29, 24u32, l27)?;
            ops::i32_store(vm, 0, l29, 28u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l18)?;
            ops::i32_store(vm, 0, l31, 4u32, l20)?;
            ops::i64_store(vm, 0, l31, 8u32, l21)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l31, 16u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l33 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l34 = s_i32_0;
    l35 = 0i64;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 1usize, l0, l16, 0i64, 0i32, host)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i64_0 = ops::i64_load(vm, 0, l36, 16u32)?;
                    l40 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l36, 24u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l37)?;
                    ops::i32_store(vm, 0, l42, 4u32, l39)?;
                    ops::i64_store(vm, 0, l42, 8u32, l40)?;
                    ops::i32_store(vm, 0, l42, 16u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l43);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_7: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l33, s_i32_1, host)?;
                    l33 = s_i32_0;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l36, 16u32)?;
            l16 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i64_ge_u(l16, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l44 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    l46 = l45;
                    l47 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
                    l49 = s_i32_1;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 36i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 36i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l49, 16u32, 7234316346693023813i64)?;
                    ops::i64_store(vm, 0, l49, 24u32, 8028901225442191136i64)?;
                    ops::i64_store(vm, 0, l49, 32u32, 7813297991429548403i64)?;
                    ops::i64_store(vm, 0, l49, 40u32, 8247343429506657897i64)?;
                    ops::i32_store8(vm, 0, l49, 48u32, 117i32)?;
                    ops::i32_store8(vm, 0, l49, 49u32, 99i32)?;
                    ops::i32_store8(vm, 0, l49, 50u32, 116i32)?;
                    ops::i32_store8(vm, 0, l49, 51u32, 32i32)?;
                    l50 = l49;
                    l51 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l52 = s_i32_1;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 8390876208520243002i64)?;
                    ops::i32_store8(vm, 0, l52, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l52, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l52, 26u32, 103i32)?;
                    ops::i32_store8(vm, 0, l52, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l52, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l52, 29u32, 116i32)?;
                    ops::i32_store8(vm, 0, l52, 30u32, 32i32)?;
                    l53 = l52;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
                    l54 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
                    l55 = s_i32_1;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l55, 16u32, l50)?;
                    ops::i32_store(vm, 0, l55, 20u32, l51)?;
                    ops::i32_store(vm, 0, l55, 24u32, l53)?;
                    ops::i32_store(vm, 0, l55, 28u32, l54)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l55, host)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store8(vm, 0, l57, 0u32, l44)?;
                    ops::i32_store(vm, 0, l57, 4u32, l46)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l57, 8u32, l47)?;
                    ops::i32_store(vm, 0, l57, 16u32, l56)?;
                    l58 = l57;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l58);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    break 'blk_4;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l59, 24u32)?;
            'blk_10: {
                if ops::i64_ne(s_i64_0, l3) != 0 {
                    l60 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    l62 = l61;
                    l63 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
                    l65 = s_i32_1;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l65, 16u32, 7596496602415265101i64)?;
                    ops::i64_store(vm, 0, l65, 24u32, 8462954687709078894i64)?;
                    ops::i32_store8(vm, 0, l65, 32u32, 99i32)?;
                    ops::i32_store8(vm, 0, l65, 33u32, 116i32)?;
                    ops::i32_store8(vm, 0, l65, 34u32, 32i32)?;
                    l66 = l65;
                    l67 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l68 = s_i32_1;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l68, 16u32, 8390876208520243002i64)?;
                    ops::i32_store8(vm, 0, l68, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l68, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l68, 26u32, 103i32)?;
                    ops::i32_store8(vm, 0, l68, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l68, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l68, 29u32, 116i32)?;
                    ops::i32_store8(vm, 0, l68, 30u32, 32i32)?;
                    l69 = l68;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
                    l70 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
                    l71 = s_i32_1;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l71, 16u32, 7813781038013181216i64)?;
                    ops::i64_store(vm, 0, l71, 24u32, 7521962889601966945i64)?;
                    ops::i64_store(vm, 0, l71, 32u32, 8007510554185393696i64)?;
                    ops::i32_store8(vm, 0, l71, 40u32, 110i32)?;
                    ops::i32_store8(vm, 0, l71, 41u32, 32i32)?;
                    ops::i32_store8(vm, 0, l71, 42u32, 105i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l71, 43u32, 116i32)?;
                    ops::i32_store8(vm, 0, l71, 44u32, 115i32)?;
                    ops::i32_store8(vm, 0, l71, 45u32, 32i32)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l72 = s_i32_2;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7306085893296519023i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 7956009103105815662i64)?;
                    ops::i32_store8(vm, 0, l72, 32u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l71, l72, host)?;
                    l73 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l74, 16u32, l66)?;
                    ops::i32_store(vm, 0, l74, 20u32, l67)?;
                    ops::i32_store(vm, 0, l74, 24u32, l69)?;
                    ops::i32_store(vm, 0, l74, 28u32, l70)?;
                    ops::i32_store(vm, 0, l74, 32u32, l73)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l64, l74, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store8(vm, 0, l76, 0u32, l60)?;
                    ops::i32_store(vm, 0, l76, 4u32, l62)?;
                    ops::i64_store(vm, 0, l76, 8u32, l63)?;
                    ops::i32_store(vm, 0, l76, 16u32, l75)?;
                    l77 = l76;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l77);
                } else {
                }
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
            l78 = s_i32_3;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l78, 16u32, 8391086146291851630i64)?;
            ops::i64_store(vm, 0, l78, 24u32, 7307484159963002226i64)?;
            ops::i32_store8(vm, 0, l78, 32u32, 108i32)?;
            ops::i32_store8(vm, 0, l78, 33u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 10usize, l0, l16, l4, l78, host)?;
            l79 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l80 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    l82 = l81;
                    s_i64_0 = ops::i64_load(vm, 0, l79, 32u32)?;
                    l83 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 40u32)?;
                    l84 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store8(vm, 0, l85, 0u32, l80)?;
                    ops::i32_store(vm, 0, l85, 4u32, l82)?;
                    ops::i64_store(vm, 0, l85, 8u32, l83)?;
                    ops::i32_store(vm, 0, l85, 16u32, l84)?;
                    l86 = l85;
                    vm.set_mapped_i32(g_map, 0usize, l7)?;
                    return Ok(l86);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l34, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            l33 = l87;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l34, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l79, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l34, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l79, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l34, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l35, 1i64, host)?;
            l35 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l79, 32u32)?;
            l16 = s_i64_0;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    'blk_12: {
        if ops::i64_eq(l35, 0i64) != 0 {
            l88 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            l90 = l89;
            l91 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
            l93 = s_i32_1;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 15i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 15i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l93, 16u32, 2819364891623452233i64)?;
            ops::i32_store8(vm, 0, l93, 24u32, 115i32)?;
            ops::i32_store8(vm, 0, l93, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l93, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l93, 27u32, 117i32)?;
            ops::i32_store8(vm, 0, l93, 28u32, 99i32)?;
            ops::i32_store8(vm, 0, l93, 29u32, 116i32)?;
            ops::i32_store8(vm, 0, l93, 30u32, 32i32)?;
            l94 = l93;
            l95 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 22i32, host)?;
            l96 = s_i32_1;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l96, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l96, 17u32, 39i32)?;
            ops::i32_store8(vm, 0, l96, 18u32, 32i32)?;
            ops::i32_store8(vm, 0, l96, 19u32, 97i32)?;
            ops::i32_store8(vm, 0, l96, 20u32, 116i32)?;
            ops::i32_store8(vm, 0, l96, 21u32, 32i32)?;
            l97 = l96;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
            l98 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l99, 16u32, 7306000180027157792i64)?;
            ops::i64_store(vm, 0, l99, 24u32, 8386019601223347299i64)?;
            ops::i64_store(vm, 0, l99, 32u32, 8007528176368839712i64)?;
            ops::i64_store(vm, 0, l99, 40u32, 7236270204636915054i64)?;
            l100 = l99;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l101 = s_i32_1;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l101, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l101, 16u32, l94)?;
            ops::i32_store(vm, 0, l101, 20u32, l95)?;
            ops::i32_store(vm, 0, l101, 24u32, l97)?;
            ops::i32_store(vm, 0, l101, 28u32, l98)?;
            ops::i32_store(vm, 0, l101, 32u32, l100)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l92, l101, host)?;
            l102 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l103 = s_i32_0;
            ops::i32_store8(vm, 0, l103, 0u32, l88)?;
            ops::i32_store(vm, 0, l103, 4u32, l90)?;
            ops::i64_store(vm, 0, l103, 8u32, l91)?;
            ops::i32_store(vm, 0, l103, 16u32, l102)?;
            l104 = l103;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l104);
        } else {
        }
    }
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l105 = s_i32_2;
    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 37i32, host)?;
    l106 = s_i32_3;
    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
    ops::i32_store(vm, 0, l106, 4u32, 21i32)?;
    ops::i32_store(vm, 0, l106, 8u32, 21i32)?;
    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l106, 16u32, 7955925892427179617i64)?;
    ops::i64_store(vm, 0, l106, 24u32, 8391093550815537516i64)?;
    ops::i32_store8(vm, 0, l106, 32u32, 114i32)?;
    ops::i32_store8(vm, 0, l106, 33u32, 117i32)?;
    ops::i32_store8(vm, 0, l106, 34u32, 99i32)?;
    ops::i32_store8(vm, 0, l106, 35u32, 116i32)?;
    ops::i32_store8(vm, 0, l106, 36u32, 32i32)?;
    l107 = l106;
    l108 = l2;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
    l109 = s_i32_3;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l109, 16u32, 7020095206286436154i64)?;
    ops::i32_store8(vm, 0, l109, 24u32, 114i32)?;
    ops::i32_store8(vm, 0, l109, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l109, 26u32, 116i32)?;
    ops::i32_store8(vm, 0, l109, 27u32, 105i32)?;
    ops::i32_store8(vm, 0, l109, 28u32, 111i32)?;
    ops::i32_store8(vm, 0, l109, 29u32, 110i32)?;
    l110 = l109;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l111 = s_i32_3;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l111, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l111, 16u32, l107)?;
    ops::i32_store(vm, 0, l111, 20u32, l108)?;
    ops::i32_store(vm, 0, l111, 24u32, l110)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l105, l111, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l0, l16, s_i32_2, host)?;
    l112 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l112, 0u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l113 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            l115 = l114;
            s_i64_0 = ops::i64_load(vm, 0, l112, 24u32)?;
            l116 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l112, 32u32)?;
            l117 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l118 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l118, 0u32, l113)?;
            ops::i32_store(vm, 0, l118, 4u32, l115)?;
            ops::i64_store(vm, 0, l118, 8u32, l116)?;
            ops::i32_store(vm, 0, l118, 16u32, l117)?;
            l119 = l118;
            vm.set_mapped_i32(g_map, 0usize, l7)?;
            return Ok(l119);
        } else {
        }
    }
    l120 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l34, host)?;
    l121 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l112, 24u32)?;
    l122 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l123 = s_i32_0;
    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
    ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
    l124 = l123;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l125 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l125, 0u32, l120)?;
    ops::i32_store(vm, 0, l125, 4u32, l121)?;
    ops::i64_store(vm, 0, l125, 8u32, l122)?;
    ops::i32_store(vm, 0, l125, 16u32, l124)?;
    l126 = l125;
    vm.set_mapped_i32(g_map, 0usize, l7)?;
    return Ok(l126);
    }

    #[inline(never)]
    pub fn f_a522e4fd1c88(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i64, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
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
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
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
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l5, 4i64, host)?;
    l7 = s_i64_0;
    l8 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l9 = s_i32_0;
    l10 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(1i32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, l8, l5, 0i32, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    l14 = l13;
                    s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
                    l15 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 24u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l12)?;
                    ops::i32_store(vm, 0, l17, 4u32, l14)?;
                    ops::i64_store(vm, 0, l17, 8u32, l15)?;
                    ops::i32_store(vm, 0, l17, 16u32, l16)?;
                    l18 = l17;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l18);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
            l8 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l8, host)?;
            l19 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l19, 32u32)?;
            'blk_5: {
                if ops::i64_le_u(s_i64_0, l5) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l19, 32u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, l7) != 0 {
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    l23 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 39i32, host)?;
                    l25 = s_i32_1;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 23i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 23i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l25, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l25, 24u32, 8386111998636879465i64)?;
                    ops::i32_store8(vm, 0, l25, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l25, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l25, 34u32, 110i32)?;
                    ops::i32_store8(vm, 0, l25, 35u32, 32i32)?;
                    ops::i32_store8(vm, 0, l25, 36u32, 97i32)?;
                    ops::i32_store8(vm, 0, l25, 37u32, 116i32)?;
                    ops::i32_store8(vm, 0, l25, 38u32, 32i32)?;
                    l26 = l25;
                    s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l27 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l28 = s_i32_1;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 16i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 16i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l28, 16u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l28, 24u32, 2338603462594687783i64)?;
                    l29 = l28;
                    l30 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 51i32, host)?;
                    l31 = s_i32_1;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 35i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 35i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l31, 16u32, 7162254444798156839i64)?;
                    ops::i64_store(vm, 0, l31, 24u32, 8461260271458215284i64)?;
                    ops::i64_store(vm, 0, l31, 32u32, 8027138760076455533i64)?;
                    ops::i64_store(vm, 0, l31, 40u32, 8461260271458217589i64)?;
                    ops::i32_store8(vm, 0, l31, 48u32, 109i32)?;
                    ops::i32_store8(vm, 0, l31, 49u32, 110i32)?;
                    ops::i32_store8(vm, 0, l31, 50u32, 32i32)?;
                    l32 = l31;
                    s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, 0i64, s_i64_2, host)?;
                    l33 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 40i32, host)?;
                    l34 = s_i32_1;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l34, 16u32, l26)?;
                    ops::i32_store(vm, 0, l34, 20u32, l27)?;
                    ops::i32_store(vm, 0, l34, 24u32, l29)?;
                    ops::i32_store(vm, 0, l34, 28u32, l30)?;
                    ops::i32_store(vm, 0, l34, 32u32, l32)?;
                    ops::i32_store(vm, 0, l34, 36u32, l33)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l34, host)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store8(vm, 0, l36, 0u32, l20)?;
                    ops::i32_store(vm, 0, l36, 4u32, l22)?;
                    ops::i64_store(vm, 0, l36, 8u32, l23)?;
                    ops::i32_store(vm, 0, l36, 16u32, l35)?;
                    l37 = l36;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l38 = s_i32_0;
            l39 = 0i64;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(1i32) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, l8, l5, 0i32, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l41 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            l43 = l42;
                            s_i64_0 = ops::i64_load(vm, 0, l40, 16u32)?;
                            l44 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 24u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store8(vm, 0, l46, 0u32, l41)?;
                            ops::i32_store(vm, 0, l46, 4u32, l43)?;
                            ops::i64_store(vm, 0, l46, 8u32, l44)?;
                            ops::i32_store(vm, 0, l46, 16u32, l45)?;
                            l47 = l46;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l47);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    'blk_10: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l38, s_i32_1, host)?;
                            l38 = s_i32_0;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l40, 16u32)?;
                    l8 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_11: {
                        if ops::i64_ge_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l48 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            l50 = l49;
                            l51 = l8;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                            l53 = s_i32_1;
                            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                            ops::i32_store(vm, 0, l53, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l53, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l53, 16u32, 7234316346693023813i64)?;
                            ops::i64_store(vm, 0, l53, 24u32, 8387498146748311328i64)?;
                            ops::i32_store8(vm, 0, l53, 32u32, 101i32)?;
                            ops::i32_store8(vm, 0, l53, 33u32, 114i32)?;
                            ops::i32_store8(vm, 0, l53, 34u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 35i32, host)?;
                            l54 = s_i32_2;
                            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                            ops::i32_store(vm, 0, l54, 4u32, 19i32)?;
                            ops::i32_store(vm, 0, l54, 8u32, 19i32)?;
                            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l54, 16u32, 7955925832414095718i64)?;
                            ops::i64_store(vm, 0, l54, 24u32, 8391093550814882163i64)?;
                            ops::i32_store8(vm, 0, l54, 32u32, 114i32)?;
                            ops::i32_store8(vm, 0, l54, 33u32, 117i32)?;
                            ops::i32_store8(vm, 0, l54, 34u32, 99i32)?;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 18i32, host)?;
                            l55 = s_i32_3;
                            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                            ops::i32_store(vm, 0, l55, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l55, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l55, 16u32, 116i32)?;
                            ops::i32_store8(vm, 0, l55, 17u32, 32i32)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l54, l55, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l53, s_i32_2, host)?;
                            l56 = s_i32_1;
                            l57 = l2;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
                            l58 = s_i32_1;
                            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                            ops::i32_store(vm, 0, l58, 4u32, 5i32)?;
                            ops::i32_store(vm, 0, l58, 8u32, 5i32)?;
                            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l58, 16u32, 39i32)?;
                            ops::i32_store8(vm, 0, l58, 17u32, 32i32)?;
                            ops::i32_store8(vm, 0, l58, 18u32, 97i32)?;
                            ops::i32_store8(vm, 0, l58, 19u32, 116i32)?;
                            ops::i32_store8(vm, 0, l58, 20u32, 32i32)?;
                            l59 = l58;
                            s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
                            s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                            l60 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                            l61 = s_i32_1;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l61, 16u32, l56)?;
                            ops::i32_store(vm, 0, l61, 20u32, l57)?;
                            ops::i32_store(vm, 0, l61, 24u32, l59)?;
                            ops::i32_store(vm, 0, l61, 28u32, l60)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l52, l61, host)?;
                            l62 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store8(vm, 0, l63, 0u32, l48)?;
                            ops::i32_store(vm, 0, l63, 4u32, l50)?;
                            ops::i64_store(vm, 0, l63, 8u32, l51)?;
                            ops::i32_store(vm, 0, l63, 16u32, l62)?;
                            l64 = l63;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l64);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l8, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l65, 0u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l8, 1i64, host)?;
                            l8 = s_i64_0;
                            break 'blk_7;
                        } else {
                        }
                    }
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 34i32, host)?;
                    l66 = s_i32_3;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 8391086146291851630i64)?;
                    ops::i64_store(vm, 0, l66, 24u32, 7307484159963002226i64)?;
                    ops::i32_store8(vm, 0, l66, 32u32, 108i32)?;
                    ops::i32_store8(vm, 0, l66, 33u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 11usize, l0, l8, l3, l66, host)?;
                    l67 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l68 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            l70 = l69;
                            s_i64_0 = ops::i64_load(vm, 0, l67, 32u32)?;
                            l71 = s_i64_0;
                            s_i32_0 = ops::i32_load(vm, 0, l67, 40u32)?;
                            l72 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store8(vm, 0, l73, 0u32, l68)?;
                            ops::i32_store(vm, 0, l73, 4u32, l70)?;
                            ops::i64_store(vm, 0, l73, 8u32, l71)?;
                            ops::i32_store(vm, 0, l73, 16u32, l72)?;
                            l74 = l73;
                            vm.set_mapped_i32(g_map, 0usize, l6)?;
                            return Ok(l74);
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, l38, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l38 = l75;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l9, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l67, 4u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l67, 8u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l39, 1i64, host)?;
                    l39 = s_i64_0;
                    s_i64_0 = ops::i64_load(vm, 0, l67, 32u32)?;
                    l8 = s_i64_0;
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            'blk_14: {
                if ops::i64_eq(l39, 0i64) != 0 {
                    l76 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    l79 = l8;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                    l81 = s_i32_1;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l81, 16u32, 7594793527623576901i64)?;
                    ops::i64_store(vm, 0, l81, 24u32, 7308895158389730405i64)?;
                    ops::i32_store8(vm, 0, l81, 32u32, 32i32)?;
                    ops::i32_store8(vm, 0, l81, 33u32, 97i32)?;
                    ops::i32_store8(vm, 0, l81, 34u32, 116i32)?;
                    ops::i32_store8(vm, 0, l81, 35u32, 32i32)?;
                    l82 = l81;
                    s_i64_1 = ops::i64_load(vm, 0, l19, 24u32)?;
                    s_i64_2 = ops::i64_load(vm, 0, l19, 32u32)?;
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, s_i64_1, s_i64_2, host)?;
                    l83 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l84 = s_i32_1;
                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                    ops::i32_store(vm, 0, l84, 4u32, 16i32)?;
                    ops::i32_store(vm, 0, l84, 8u32, 16i32)?;
                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l84, 16u32, 2334382385932429600i64)?;
                    ops::i64_store(vm, 0, l84, 24u32, 2338603462594687783i64)?;
                    l85 = l84;
                    l86 = l2;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 17i32, host)?;
                    l87 = s_i32_1;
                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                    ops::i32_store(vm, 0, l87, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l87, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l87, 16u32, 39i32)?;
                    l88 = l87;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
                    l89 = s_i32_1;
                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                    ops::i32_store(vm, 0, l89, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l89, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l89, 16u32, l82)?;
                    ops::i32_store(vm, 0, l89, 20u32, l83)?;
                    ops::i32_store(vm, 0, l89, 24u32, l85)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l89, 28u32, l86)?;
                    ops::i32_store(vm, 0, l89, 32u32, l88)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l80, l89, host)?;
                    l90 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store8(vm, 0, l91, 0u32, l76)?;
                    ops::i32_store(vm, 0, l91, 4u32, l78)?;
                    ops::i64_store(vm, 0, l91, 8u32, l79)?;
                    ops::i32_store(vm, 0, l91, 16u32, l90)?;
                    l92 = l91;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l92);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_15: {
        if ops::i64_eq(l10, 0i64) != 0 {
            l93 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
            l96 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 30i32, host)?;
            l98 = s_i32_1;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l98, 16u32, 8297636454023913806i64)?;
            ops::i32_store8(vm, 0, l98, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l98, 25u32, 114i32)?;
            ops::i32_store8(vm, 0, l98, 26u32, 117i32)?;
            ops::i32_store8(vm, 0, l98, 27u32, 99i32)?;
            ops::i32_store8(vm, 0, l98, 28u32, 116i32)?;
            ops::i32_store8(vm, 0, l98, 29u32, 32i32)?;
            l99 = l98;
            l100 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
            l101 = s_i32_1;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l101, 16u32, 39i32)?;
            ops::i32_store8(vm, 0, l101, 17u32, 32i32)?;
            ops::i32_store8(vm, 0, l101, 18u32, 97i32)?;
            ops::i32_store8(vm, 0, l101, 19u32, 116i32)?;
            ops::i32_store8(vm, 0, l101, 20u32, 32i32)?;
            l102 = l101;
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
            l103 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 48i32, host)?;
            l104 = s_i32_1;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l104, 16u32, 7306000180027157792i64)?;
            ops::i64_store(vm, 0, l104, 24u32, 8386019601223347299i64)?;
            ops::i64_store(vm, 0, l104, 32u32, 8007528176368839712i64)?;
            ops::i64_store(vm, 0, l104, 40u32, 7236270204636915054i64)?;
            l105 = l104;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 36i32, host)?;
            l106 = s_i32_1;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l106, 16u32, l99)?;
            ops::i32_store(vm, 0, l106, 20u32, l100)?;
            ops::i32_store(vm, 0, l106, 24u32, l102)?;
            ops::i32_store(vm, 0, l106, 28u32, l103)?;
            ops::i32_store(vm, 0, l106, 32u32, l105)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l97, l106, host)?;
            l107 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l108 = s_i32_0;
            ops::i32_store8(vm, 0, l108, 0u32, l93)?;
            ops::i32_store(vm, 0, l108, 4u32, l95)?;
            ops::i64_store(vm, 0, l108, 8u32, l96)?;
            ops::i32_store(vm, 0, l108, 16u32, l107)?;
            l109 = l108;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l109);
        } else {
        }
    }
    l110 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l9, host)?;
    l111 = s_i32_0;
    l112 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    l114 = l113;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l115 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l115, 0u32, l110)?;
    ops::i32_store(vm, 0, l115, 4u32, l111)?;
    ops::i64_store(vm, 0, l115, 8u32, l112)?;
    ops::i32_store(vm, 0, l115, 16u32, l114)?;
    l116 = l115;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l116);
    }

    #[inline(never)]
    pub fn f_6bb1c839f06e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i64, p8: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i64 = p7;
    let mut l8: i64 = p8;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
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
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l9 = s_i32_0;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l10 = s_i32_2;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l10, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l10, 20u32, 99i32)?;
    ops::i32_store8(vm, 0, l10, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l1, l10, l7, l8, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
            l15 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 24u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l12)?;
            ops::i32_store(vm, 0, l17, 4u32, l14)?;
            ops::i64_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 16u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l9)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l19 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
    l20 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
    l21 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_1 = ops::i64_load(vm, 0, l22, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 24u32)?;
            s_i32_0 = ops::i64_eq(s_i64_0, l20);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i64_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l21, l19, l20, l6, l7, l8, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i64_i64_ret_i32(vm, c_map, 6usize, l0, l21, l19, l6, l7, l8, host)?;
        }
    }
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l9)?;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_1), 10i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
    l26 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, l5, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l3, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l26, l25, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l26, s_i32_1, host)?;
    l27 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l26, host)?;
    l28 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
    l29 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l27)?;
    ops::i32_store(vm, 0, l32, 4u32, l28)?;
    ops::i64_store(vm, 0, l32, 8u32, l29)?;
    ops::i32_store(vm, 0, l32, 16u32, l31)?;
    l33 = l32;
    vm.set_mapped_i32(g_map, 0usize, l9)?;
    return Ok(l33);
    }

}
