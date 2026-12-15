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

//! Generated native Rust WebAssembly substitute descriptors `85900_46292`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_2_CALLEES: &[usize] = &[0usize];
const FN_3_CALLEES: &[usize] = &[0usize];
const FN_4_CALLEES: &[usize] = &[0usize];
const FN_5_CALLEES: &[usize] = &[0usize];
const FN_6_CALLEES: &[usize] = &[0usize];
const FN_10_CALLEES: &[usize] = &[1usize, 0usize];
const FN_11_GLOBALS: &[usize] = &[8usize];
const FN_11_CALLEES: &[usize] = &[1usize, 1usize, 3usize];
const FN_12_GLOBALS: &[usize] = &[8usize];
const FN_12_CALLEES: &[usize] = &[0usize];
const FN_13_GLOBALS: &[usize] = &[5usize, 4usize, 6usize];
const FN_14_GLOBALS: &[usize] = &[2usize, 3usize, 4usize];
const FN_14_CALLEES: &[usize] = &[2usize];
const FN_15_GLOBALS: &[usize] = &[2usize, 3usize, 4usize];
const FN_15_CALLEES: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[1usize];
const FN_17_GLOBALS: &[usize] = &[2usize, 3usize, 4usize];
const FN_17_CALLEES: &[usize] = &[2usize, 0usize];
const FN_18_CALLEES: &[usize] = &[0usize, 0usize];
const FN_19_CALLEES: &[usize] = &[0usize, 1usize];
const FN_20_CALLEES: &[usize] = &[3usize];
const FN_21_CALLEES: &[usize] = &[1usize];
const FN_22_CALLEES: &[usize] = &[4usize, 0usize];
const FN_23_CALLEES: &[usize] = &[0usize, 4usize, 0usize];
const FN_24_GLOBALS: &[usize] = &[4usize];
const FN_24_CALLEES: &[usize] = &[2usize];
const FN_25_GLOBALS: &[usize] = &[4usize];
const FN_25_CALLEES: &[usize] = &[2usize, 1usize];
const FN_26_GLOBALS: &[usize] = &[2usize, 3usize, 10usize];
const FN_26_CALLEES: &[usize] = &[2usize, 1usize, 1usize, 0usize, 2usize];
const FN_27_GLOBALS: &[usize] = &[4usize, 7usize, 8usize, 9usize];
const FN_27_CALLEES: &[usize] = &[2usize, 3usize, 1usize, 4usize, 0usize];
const FN_28_GLOBALS: &[usize] = &[4usize, 9usize];
const FN_28_CALLEES: &[usize] = &[2usize];
const FN_29_CALLEES: &[usize] = &[1usize, 0usize];
const FN_30_GLOBALS: &[usize] = &[4usize, 9usize, 7usize, 8usize];
const FN_30_CALLEES: &[usize] = &[2usize, 4usize, 2usize, 0usize, 0usize, 5usize];
const FN_31_GLOBALS: &[usize] = &[4usize, 9usize, 8usize];
const FN_31_CALLEES: &[usize] = &[2usize, 3usize, 1usize, 1usize, 0usize, 2usize, 0usize, 0usize, 0usize, 4usize];
const FN_32_GLOBALS: &[usize] = &[11usize];
const FN_32_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_33_GLOBALS: &[usize] = &[11usize];
const FN_33_CALLEES: &[usize] = &[6usize, 2usize, 0usize, 2usize];
const FN_34_CALLEES: &[usize] = &[6usize, 1usize, 4usize, 1usize, 0usize];
const FN_35_GLOBALS: &[usize] = &[12usize];
const FN_35_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_36_GLOBALS: &[usize] = &[12usize];
const FN_36_CALLEES: &[usize] = &[7usize, 2usize, 0usize, 2usize];
const FN_37_GLOBALS: &[usize] = &[12usize];
const FN_37_CALLEES: &[usize] = &[0usize];
const FN_38_GLOBALS: &[usize] = &[10usize, 9usize];
const FN_38_CALLEES: &[usize] = &[2usize, 0usize];
const FN_39_GLOBALS: &[usize] = &[8usize, 4usize, 7usize, 9usize];
const FN_39_CALLEES: &[usize] = &[1usize, 2usize, 8usize, 2usize, 1usize, 3usize, 1usize, 0usize, 4usize, 2usize, 0usize, 0usize, 7usize, 2usize, 0usize, 0usize];
const FN_40_GLOBALS: &[usize] = &[9usize];
const FN_40_CALLEES: &[usize] = &[0usize, 9usize];
const FN_41_GLOBALS: &[usize] = &[4usize, 9usize];
const FN_41_CALLEES: &[usize] = &[2usize, 3usize, 5usize, 1usize, 0usize];
const FN_42_GLOBALS: &[usize] = &[9usize];
const FN_42_CALLEES: &[usize] = &[0usize, 2usize, 9usize, 6usize];
const FN_43_CALLEES: &[usize] = &[7usize, 0usize];
const FN_44_GLOBALS: &[usize] = &[13usize];
const FN_44_CALLEES: &[usize] = &[1usize, 0usize, 7usize];
const FN_45_GLOBALS: &[usize] = &[14usize];
const FN_45_CALLEES: &[usize] = &[0usize, 2usize];
const FN_48_CALLEES: &[usize] = &[4usize];
const FN_51_GLOBALS: &[usize] = &[14usize];
const FN_51_CALLEES: &[usize] = &[2usize, 0usize, 0usize, 2usize];
const FN_52_GLOBALS: &[usize] = &[14usize];
const FN_52_CALLEES: &[usize] = &[2usize, 0usize, 0usize, 2usize];
const FN_53_CALLEES: &[usize] = &[10usize];
const FN_54_GLOBALS: &[usize] = &[8usize];
const FN_54_CALLEES: &[usize] = &[1usize, 1usize, 1usize, 4usize];
const FN_55_GLOBALS: &[usize] = &[8usize];
const FN_55_CALLEES: &[usize] = &[2usize, 1usize, 1usize, 1usize, 1usize, 4usize];
const FN_56_GLOBALS: &[usize] = &[6usize, 8usize, 5usize];
const FN_56_CALLEES: &[usize] = &[3usize, 1usize];
const FN_57_GLOBALS: &[usize] = &[8usize];
const FN_57_CALLEES: &[usize] = &[2usize, 3usize, 7usize];
const FN_58_GLOBALS: &[usize] = &[9usize];
const FN_58_CALLEES: &[usize] = &[2usize, 5usize, 7usize];
const FN_59_GLOBALS: &[usize] = &[2usize, 3usize, 9usize];
const FN_59_CALLEES: &[usize] = &[0usize, 5usize];
const FN_60_GLOBALS: &[usize] = &[9usize, 8usize];
const FN_60_CALLEES: &[usize] = &[3usize, 0usize, 1usize, 1usize, 2usize, 2usize, 2usize, 9usize];
const FN_61_CALLEES: &[usize] = &[1usize, 0usize, 0usize];
const FN_62_CALLEES: &[usize] = &[10usize, 1usize, 1usize, 1usize, 0usize];
const FN_63_CALLEES: &[usize] = &[1usize];
const FN_64_GLOBALS: &[usize] = &[26usize];
const FN_64_CALLEES: &[usize] = &[0usize, 2usize];
const FN_65_GLOBALS: &[usize] = &[26usize];
const FN_66_GLOBALS: &[usize] = &[8usize];
const FN_66_CALLEES: &[usize] = &[0usize, 3usize, 8usize, 11usize, 5usize, 1usize, 2usize, 2usize, 3usize, 3usize, 16usize, 4usize, 1usize];
const FN_67_GLOBALS: &[usize] = &[8usize];
const FN_67_CALLEES: &[usize] = &[1usize, 1usize, 5usize, 18usize, 3usize, 0usize, 11usize, 2usize, 3usize, 5usize, 2usize, 3usize, 16usize, 4usize, 1usize];
const FN_70_GLOBALS: &[usize] = &[9usize, 8usize, 17usize, 4usize, 26usize];
const FN_70_CALLEES: &[usize] = &[3usize, 0usize, 12usize, 13usize, 11usize, 1usize, 2usize, 2usize, 1usize, 10usize, 9usize, 2usize, 5usize, 8usize, 14usize, 15usize, 0usize, 9usize, 10usize];
const FN_71_GLOBALS: &[usize] = &[8usize, 9usize, 15usize, 22usize];
const FN_71_CALLEES: &[usize] = &[1usize, 0usize, 1usize, 3usize, 6usize, 2usize, 9usize, 5usize, 2usize, 8usize, 11usize, 2usize, 16usize, 14usize];
const FN_72_CALLEES: &[usize] = &[1usize];
const FN_73_CALLEES: &[usize] = &[1usize];
const FN_74_GLOBALS: &[usize] = &[14usize, 15usize, 16usize];
const FN_74_CALLEES: &[usize] = &[1usize, 5usize, 0usize, 3usize, 4usize];
const FN_75_GLOBALS: &[usize] = &[16usize];
const FN_75_CALLEES: &[usize] = &[0usize, 0usize];
const FN_76_GLOBALS: &[usize] = &[16usize];
const FN_76_CALLEES: &[usize] = &[0usize, 0usize];
const FN_77_GLOBALS: &[usize] = &[16usize];
const FN_77_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_78_GLOBALS: &[usize] = &[16usize, 15usize];
const FN_78_CALLEES: &[usize] = &[0usize, 2usize, 0usize];
const FN_79_GLOBALS: &[usize] = &[16usize, 15usize];
const FN_79_CALLEES: &[usize] = &[0usize, 2usize, 0usize];
const FN_80_GLOBALS: &[usize] = &[16usize];
const FN_80_CALLEES: &[usize] = &[3usize, 0usize, 2usize, 0usize, 3usize, 4usize];
const FN_81_GLOBALS: &[usize] = &[16usize];
const FN_81_CALLEES: &[usize] = &[4usize, 0usize, 2usize, 0usize, 3usize];
const FN_82_CALLEES: &[usize] = &[10usize, 0usize, 11usize, 4usize, 8usize, 5usize];
const FN_83_GLOBALS: &[usize] = &[14usize, 15usize];
const FN_83_CALLEES: &[usize] = &[0usize];
const FN_84_GLOBALS: &[usize] = &[14usize, 15usize];
const FN_84_CALLEES: &[usize] = &[0usize];
const FN_85_GLOBALS: &[usize] = &[14usize];
const FN_85_CALLEES: &[usize] = &[0usize, 12usize];
const FN_86_GLOBALS: &[usize] = &[14usize, 15usize];
const FN_86_CALLEES: &[usize] = &[0usize, 0usize, 4usize, 5usize];
const FN_87_CALLEES: &[usize] = &[2usize, 0usize];
const FN_88_GLOBALS: &[usize] = &[16usize];
const FN_88_CALLEES: &[usize] = &[4usize, 3usize, 0usize, 2usize, 0usize];
const FN_89_GLOBALS: &[usize] = &[16usize, 15usize, 8usize];
const FN_89_CALLEES: &[usize] = &[2usize, 0usize, 3usize, 16usize, 12usize, 0usize, 0usize, 14usize, 8usize, 2usize, 3usize, 12usize, 3usize, 1usize, 1usize, 15usize, 1usize, 5usize, 3usize, 1usize, 4usize, 5usize, 8usize];
const FN_90_GLOBALS: &[usize] = &[16usize];
const FN_90_CALLEES: &[usize] = &[0usize, 2usize, 0usize];
const FN_91_GLOBALS: &[usize] = &[16usize];
const FN_91_CALLEES: &[usize] = &[1usize, 0usize, 2usize, 0usize, 3usize];
const FN_92_CALLEES: &[usize] = &[2usize, 0usize];
const FN_93_GLOBALS: &[usize] = &[16usize];
const FN_93_CALLEES: &[usize] = &[0usize, 2usize, 0usize, 6usize];
const FN_94_GLOBALS: &[usize] = &[16usize];
const FN_94_CALLEES: &[usize] = &[0usize, 0usize, 2usize, 0usize, 3usize];
const FN_95_CALLEES: &[usize] = &[0usize, 1usize];
const FN_96_CALLEES: &[usize] = &[2usize, 0usize, 2usize];
const FN_97_CALLEES: &[usize] = &[2usize, 2usize];
const FN_98_CALLEES: &[usize] = &[4usize];
const FN_99_CALLEES: &[usize] = &[4usize, 0usize];
const FN_100_CALLEES: &[usize] = &[4usize];
const FN_101_CALLEES: &[usize] = &[4usize, 0usize];
const FN_102_CALLEES: &[usize] = &[4usize, 1usize];
const FN_103_CALLEES: &[usize] = &[4usize, 1usize];
const FN_104_CALLEES: &[usize] = &[4usize, 0usize];
const FN_105_CALLEES: &[usize] = &[4usize, 0usize];
const FN_106_GLOBALS: &[usize] = &[8usize];
const FN_106_CALLEES: &[usize] = &[2usize, 1usize, 4usize, 0usize, 0usize, 0usize];
const FN_107_GLOBALS: &[usize] = &[11usize, 12usize, 8usize];
const FN_107_CALLEES: &[usize] = &[1usize, 4usize, 2usize, 0usize, 0usize, 0usize];
const FN_108_GLOBALS: &[usize] = &[17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize];
const FN_108_CALLEES: &[usize] = &[0usize, 1usize, 8usize];
const FN_109_GLOBALS: &[usize] = &[17usize, 18usize, 20usize, 19usize, 21usize, 8usize];
const FN_109_CALLEES: &[usize] = &[4usize, 13usize, 0usize, 5usize, 17usize, 6usize, 6usize, 7usize, 7usize, 1usize, 14usize, 2usize];
const FN_110_CALLEES: &[usize] = &[7usize, 1usize];
const FN_111_CALLEES: &[usize] = &[6usize, 7usize, 1usize];
const FN_112_CALLEES: &[usize] = &[1usize];
const FN_113_CALLEES: &[usize] = &[1usize];
const FN_114_GLOBALS: &[usize] = &[14usize];
const FN_114_CALLEES: &[usize] = &[12usize, 6usize, 0usize, 6usize, 7usize, 0usize, 7usize, 1usize, 6usize, 15usize];
const FN_115_GLOBALS: &[usize] = &[14usize, 8usize, 15usize];
const FN_115_CALLEES: &[usize] = &[12usize, 0usize, 1usize, 8usize, 13usize, 0usize, 5usize, 6usize, 6usize, 7usize, 7usize, 4usize, 5usize, 17usize, 1usize, 2usize, 8usize, 4usize, 14usize, 2usize];
const FN_116_GLOBALS: &[usize] = &[25usize];
const FN_117_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_118_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_119_CALLEES: &[usize] = &[2usize, 0usize, 0usize];
const FN_120_CALLEES: &[usize] = &[10usize, 0usize, 2usize];
const FN_121_CALLEES: &[usize] = &[2usize, 1usize, 0usize, 2usize];
const FN_122_CALLEES: &[usize] = &[10usize, 11usize, 2usize, 0usize, 16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 2usize, 0usize];
const FN_124_CALLEES: &[usize] = &[16usize, 2usize, 0usize, 11usize, 1usize, 4usize, 0usize, 10usize, 9usize];
const FN_125_GLOBALS: &[usize] = &[14usize, 15usize];
const FN_125_CALLEES: &[usize] = &[10usize, 14usize, 2usize, 0usize, 0usize, 11usize, 5usize, 4usize, 8usize, 4usize, 8usize, 2usize, 9usize, 6usize, 2usize, 1usize, 2usize];
const FN_126_GLOBALS: &[usize] = &[17usize, 20usize];
const FN_126_CALLEES: &[usize] = &[6usize];
const FN_127_CALLEES: &[usize] = &[3usize, 6usize, 1usize, 6usize, 7usize];
const FN_128_CALLEES: &[usize] = &[6usize, 3usize, 1usize, 7usize];
const FN_129_GLOBALS: &[usize] = &[14usize];
const FN_129_CALLEES: &[usize] = &[4usize, 0usize, 4usize, 17usize, 7usize, 6usize, 2usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[21usize, 12usize, 8usize];
const FN_130_CALLEES: &[usize] = &[2usize, 1usize, 0usize, 14usize, 3usize, 3usize, 10usize, 11usize, 2usize, 4usize, 9usize, 0usize, 0usize, 0usize, 12usize, 17usize, 7usize, 6usize, 1usize, 8usize, 12usize, 1usize, 14usize, 6usize];
const FN_131_GLOBALS: &[usize] = &[15usize, 14usize, 17usize, 20usize];
const FN_131_CALLEES: &[usize] = &[7usize, 3usize, 2usize, 4usize, 17usize, 6usize, 6usize, 1usize, 10usize, 14usize, 3usize, 12usize, 4usize, 5usize, 2usize, 1usize, 0usize, 2usize, 3usize, 0usize, 11usize, 8usize, 5usize, 4usize, 8usize, 4usize, 2usize, 5usize, 7usize, 8usize, 20usize, 2usize, 0usize, 5usize, 13usize, 19usize, 9usize, 6usize, 2usize, 6usize, 7usize, 0usize, 1usize, 0usize, 6usize, 7usize, 15usize];
const FN_132_GLOBALS: &[usize] = &[17usize, 8usize, 22usize, 24usize, 20usize];
const FN_132_CALLEES: &[usize] = &[3usize, 13usize, 0usize, 5usize, 1usize, 2usize, 0usize, 1usize, 0usize, 2usize, 11usize, 1usize, 4usize, 6usize, 17usize, 18usize, 14usize, 6usize, 14usize, 2usize];
const FN_133_CALLEES: &[usize] = &[10usize, 14usize, 1usize, 6usize, 16usize, 2usize, 0usize, 11usize];
const FN_134_CALLEES: &[usize] = &[1usize, 1usize, 0usize, 18usize, 14usize, 6usize];
const FN_135_GLOBALS: &[usize] = &[22usize, 23usize, 17usize, 20usize, 16usize, 24usize, 8usize];
const FN_135_CALLEES: &[usize] = &[13usize, 6usize, 7usize, 6usize, 7usize, 17usize, 2usize, 0usize, 6usize, 14usize, 2usize];
const FN_136_GLOBALS: &[usize] = &[16usize];
const FN_136_CALLEES: &[usize] = &[2usize, 0usize, 1usize];
const FN_137_GLOBALS: &[usize] = &[16usize, 22usize, 24usize, 8usize];
const FN_137_CALLEES: &[usize] = &[0usize, 7usize, 2usize, 10usize, 0usize, 0usize, 8usize, 13usize, 6usize, 4usize, 17usize, 7usize, 1usize, 14usize, 2usize];
const FN_138_GLOBALS: &[usize] = &[1usize, 0usize, 2usize, 3usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 22usize, 25usize, 26usize, 8usize];
const FN_138_CALLEES: &[usize] = &[1usize, 2usize, 1usize, 0usize, 11usize, 2usize, 6usize, 5usize, 7usize, 8usize, 9usize, 10usize, 17usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_97792::ChunkFns::f_c3c38438e718, step: None, globals: FN_31_GLOBALS, callees: FN_31_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_b328a5b3de62, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_93892::ChunkFns::f_9693212ca01e, step: None, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_74a18af904ea, step: None, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_f10e8e8f4563, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_80919163decd, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_8e46b6a222d4, step: None, globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_ef670a0e1ea9, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_93892::ChunkFns::f_1e02297f31e0, step: None, globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_93892::ChunkFns::f_f1b6af93fb32, step: None, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_dd1241fe6cf1, step: None, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d4c025762b43, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_9b191e5adcb6, step: None, globals: &[], callees: FN_133_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d74503624918, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_98092::ChunkFns::f_172145690ed3, step: None, globals: FN_24_GLOBALS, callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_97792::ChunkFns::f_21f91789f452, step: None, globals: FN_30_GLOBALS, callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_f650b1f6d5c0, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2cefce4c8322, step: None, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_68175a62c5a3, step: None, globals: &[], callees: FN_96_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_93892::ChunkFns::f_8f08ffff3228, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_45b261bd149a, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d6fb1459d2b3, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_6377459a1ca7, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_606531429a4e, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_c2993c3ab370, step: None, globals: &[], callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_ee5b9a1e2cca, step: None, globals: &[], callees: FN_134_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_faf19bb46630, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_804bcb3bffee, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_93892::ChunkFns::f_765e3b6725b0, step: None, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_40357722214e, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_5b69924e2be0, step: None, globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_df482d2d4cc0, step: None, globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_bb59402bccbb, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_0d0ddbfe6d4f, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_28a69e9e59e1, step: None, globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_6603129d973c, step: None, globals: &[], callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d1bc781a1309, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_a76e9b576c20, step: None, globals: &[], callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_f6d2ef4f3f2e, step: None, globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_a9d342bdedeb, step: None, globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_93892::ChunkFns::f_f73f93983f9b, step: None, globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_88cb85784892, step: None, globals: &[], callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e7a4044f0d2b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_6541423a5010, step: None, globals: FN_37_GLOBALS, callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_e53557bf66a6, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_011102bec156, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fe7dfe4056d1, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_4b11a8dbace7, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_8460c144a146, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_91b951481d84, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d2638538dd5c, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_7895da414518, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_eee47244ffea, step: None, globals: FN_13_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_33d9397a9e62, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_98092::ChunkFns::f_d86ce0c20d7c, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_91b30e1f73f6, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_da980388ffdf, step: None, globals: FN_32_GLOBALS, callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_da980388ffdf, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e685034a7b1f, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_97792::ChunkFns::f_eb4ee661b118, step: None, globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_5a3faeac83cc, step: None, globals: FN_51_GLOBALS, callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_3a91befe1b31, step: None, globals: FN_52_GLOBALS, callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_87792::ChunkFns::f_83d5ea6a9bd3, step: None, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_1b5aea5d3300, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2bdf5cb96add, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2a1d617e2b9b, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_a331f6832599, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_1e3cab512a1f, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_3df5410cdbc6, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_92692::ChunkFns::f_4a4290f34e37, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d2c9e892a39b, step: None, globals: &[], callees: FN_127_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_547390343290, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fa53cbc8b8e2, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fd23c86481e8, step: None, globals: &[], callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_330cc54dfe5f, step: None, globals: &[], callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_64a505d9058e, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_b33e5c55e33b, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_b287ad8aff73, step: None, globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_6578888fa82d, step: None, globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_93892::ChunkFns::f_1686503eea96, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d9114871321c, step: None, globals: FN_12_GLOBALS, callees: FN_12_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_9f0cfe077918, step: None, globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_b6465afc5c04, step: None, globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_04ab383a59ff, step: None, globals: &[], callees: FN_103_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_4ebacdfe8a59, step: None, globals: FN_0_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d75d23feed4c, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_28c9f00dfafe, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_966d8361bd59, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e6f145d2611f, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_33b48f17c740, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d421a00c320b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_50006699423b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_bae6c4cc11cd, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_92692::ChunkFns::f_8a53d047d87b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_bc3388e625a8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_42a104acc417, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_116df9730afc, step: None, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_eea9c72e9bbf, step: None, globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_1e5631983236, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2316442e919c, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_37f7c6665108, step: None, globals: &[], callees: FN_121_CALLEES },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_98092::ChunkFns::f_fb409e9e8f31, step: None, globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_61269a39499c, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e1da158cf2f4, step: None, globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_660c8cd495e9, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_2aadef864745, step: None, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_dd634da6a619, step: None, globals: &[], callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_a9ad1d6e0773, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_dd4b9b886071, step: None, globals: FN_14_GLOBALS, callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_712ad35a2cd7, step: None, globals: FN_15_GLOBALS, callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_4bc571d6e4ed, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_4bc571d6e4ed, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_8f9c715219eb, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_98092::ChunkFns::f_d34e63a11334, step: None, globals: FN_54_GLOBALS, callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_46292::ChunkFns::f_28cddfc3a5b4, step: None, globals: FN_55_GLOBALS, callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_98092::ChunkFns::f_1648ce861b2f, step: None, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_613b304afd80, step: None, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d8deb7c2abe4, step: None, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d3b67f4a1993, step: None, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_1acadfed1aa1, step: None, globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_7f54a2e12062, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_43cf5caf9c17, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_d512512941df, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_bfc3c3cb881f, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_04092::ChunkFns::f_742e194c2677, step: None, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_0b53e33cb013, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_362b724754ab, step: None, globals: FN_116_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_3f35394f3961, step: None, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_41df5ed7f23a, step: None, globals: FN_17_GLOBALS, callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_ec9a541b51d3, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_13c50591527a, step: None, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_98092::ChunkFns::f_8a752c86bf59, step: None, globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_db52aed80eed, step: None, globals: FN_65_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_87792::ChunkFns::f_d45de3f711c4, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_ed662a5eede2, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fbe28c2a4ea2, step: None, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_c3c437981c4e, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_380dce2c394a, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_79292_1::ChunkFns::f_4bfa1c97c0fa, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (2229904u128, [0x5b, 0x6b, 0x4f, 0x19, 0x26, 0x67, 0x78, 0xac, 0x4a, 0xbe, 0x45, 0xc1, 0xf0, 0xc8, 0x49, 0x46, 0x0b, 0x91, 0x80, 0x5e, 0xcd, 0x0b, 0x9d, 0x26, 0x89, 0x96, 0x77, 0x61, 0x9d, 0xd1, 0x68, 0xb7]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_46292/f1680@l8590053876",
    accounting_version: 2u32,
    wasm_sha256: [0x69, 0x41, 0xa5, 0xc1, 0x6c, 0xd6, 0xed, 0x30, 0xe2, 0x76, 0x7e, 0xce, 0x12, 0x8c, 0x3f, 0x87, 0x7d, 0x7c, 0x45, 0xc0, 0xe1, 0xc3, 0x49, 0x70, 0x73, 0x76, 0x26, 0x86, 0x3e, 0x24, 0x5a, 0x37],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 0i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i32 = 0i32;
    let g5: i32 = 0i32;
    let g6: i32 = 0i32;
    let g7: i32 = 0i32;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let g15: i32 = 0i32;
    let g16: i32 = 0i32;
    let g17: i32 = 0i32;
    let g18: i32 = 0i32;
    let g19: i32 = 0i32;
    let g20: i32 = 0i32;
    let g21: i32 = 0i32;
    let g22: i32 = 0i32;
    let g23: i32 = 0i32;
    let g24: i32 = 0i32;
    let g25: i32 = 1i32;
    let g26: i32 = 0i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26];
    Box::new(SubstituteInstance { vm })
}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "arena_ptr" => self.vm.globals_i32.get(0usize).copied(),
            "arena_cap" => self.vm.globals_i32.get(1usize).copied(),
            "cur_ptr" => self.vm.globals_i32.get(2usize).copied(),
            "cur_end" => self.vm.globals_i32.get(3usize).copied(),
            "dec_cp" => self.vm.globals_i32.get(4usize).copied(),
            "dec_raw_ptr" => self.vm.globals_i32.get(5usize).copied(),
            "dec_raw_len" => self.vm.globals_i32.get(6usize).copied(),
            "ret_ptr" => self.vm.globals_i32.get(7usize).copied(),
            "ret_len" => self.vm.globals_i32.get(8usize).copied(),
            "ret_aux" => self.vm.globals_i32.get(9usize).copied(),
            "builtin_entries" => self.vm.globals_i32.get(10usize).copied(),
            "out_globals" => self.vm.globals_i32.get(11usize).copied(),
            "out_routines" => self.vm.globals_i32.get(12usize).copied(),
            "alloc_fn_plus1" => self.vm.globals_i32.get(13usize).copied(),
            "type_table" => self.vm.globals_i32.get(14usize).copied(),
            "all_structs" => self.vm.globals_i32.get(15usize).copied(),
            "modules_buf" => self.vm.globals_i32.get(16usize).copied(),
            "uses_shadow" => self.vm.globals_i32.get(17usize).copied(),
            "sh_base_glob" => self.vm.globals_i32.get(18usize).copied(),
            "sh_lim_glob" => self.vm.globals_i32.get(19usize).copied(),
            "sh_sp_glob" => self.vm.globals_i32.get(20usize).copied(),
            "sh_push_fn" => self.vm.globals_i32.get(21usize).copied(),
            "has_top_vals" => self.vm.globals_i32.get(22usize).copied(),
            "init_flag_glob" => self.vm.globals_i32.get(23usize).copied(),
            "init_fn_idx" => self.vm.globals_i32.get(24usize).copied(),
            "next_rout_uid" => self.vm.globals_i32.get(25usize).copied(),
            "self_target_stk" => self.vm.globals_i32.get(26usize).copied(),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, _val: i32) -> bool {
        false
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 19usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

pub mod desc_1 {
use super::*;

const FN_3_CALLEES: &[usize] = &[0usize];
const FN_4_CALLEES: &[usize] = &[0usize];
const FN_5_CALLEES: &[usize] = &[0usize];
const FN_6_CALLEES: &[usize] = &[0usize];
const FN_7_CALLEES: &[usize] = &[0usize];
const FN_8_CALLEES: &[usize] = &[0usize];
const FN_12_CALLEES: &[usize] = &[2usize, 1usize, 0usize];
const FN_13_CALLEES: &[usize] = &[2usize, 2usize];
const FN_14_CALLEES: &[usize] = &[1usize];
const FN_22_CALLEES: &[usize] = &[0usize, 1usize, 0usize];
const FN_23_CALLEES: &[usize] = &[0usize, 1usize, 1usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize, 2usize];
const FN_27_CALLEES: &[usize] = &[0usize];
const FN_28_CALLEES: &[usize] = &[0usize];
const FN_29_CALLEES: &[usize] = &[0usize];
const FN_30_CALLEES: &[usize] = &[4usize, 0usize];
const FN_31_CALLEES: &[usize] = &[4usize, 0usize];
const FN_32_CALLEES: &[usize] = &[3usize, 0usize];
const FN_33_CALLEES: &[usize] = &[0usize];
const FN_34_CALLEES: &[usize] = &[0usize, 3usize];
const FN_36_CALLEES: &[usize] = &[3usize, 4usize, 0usize, 1usize, 0usize];
const FN_37_CALLEES: &[usize] = &[0usize, 3usize, 0usize];
const FN_38_CALLEES: &[usize] = &[4usize, 0usize, 1usize, 0usize];
const FN_39_CALLEES: &[usize] = &[1usize, 0usize];
const FN_40_GLOBALS: &[usize] = &[1usize];
const FN_42_CALLEES: &[usize] = &[1usize, 4usize, 0usize];
const FN_43_CALLEES: &[usize] = &[4usize, 1usize, 0usize, 1usize, 3usize];
const FN_44_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_45_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_45_CALLEES: &[usize] = &[3usize, 8usize, 0usize];
const FN_46_GLOBALS: &[usize] = &[4usize];
const FN_46_CALLEES: &[usize] = &[0usize, 3usize, 4usize];
const FN_47_CALLEES: &[usize] = &[4usize, 3usize];
const FN_48_CALLEES: &[usize] = &[1usize, 0usize];
const FN_49_CALLEES: &[usize] = &[1usize, 1usize];
const FN_51_CALLEES: &[usize] = &[4usize, 0usize];
const FN_52_CALLEES: &[usize] = &[4usize, 0usize];
const FN_53_CALLEES: &[usize] = &[4usize];
const FN_54_CALLEES: &[usize] = &[4usize];
const FN_56_CALLEES: &[usize] = &[3usize];
const FN_57_CALLEES: &[usize] = &[4usize, 3usize, 1usize];
const FN_58_CALLEES: &[usize] = &[10usize, 4usize, 0usize];
const FN_59_CALLEES: &[usize] = &[4usize, 3usize, 1usize];
const FN_60_CALLEES: &[usize] = &[2usize, 4usize, 3usize, 1usize, 8usize, 10usize];
const FN_61_GLOBALS: &[usize] = &[0usize, 1usize, 0usize];
const FN_61_CALLEES: &[usize] = &[4usize, 3usize, 0usize, 1usize];
const FN_62_GLOBALS: &[usize] = &[0usize, 1usize, 0usize, 1usize];
const FN_62_CALLEES: &[usize] = &[4usize, 3usize, 11usize];
const FN_63_GLOBALS: &[usize] = &[0usize, 1usize, 0usize, 1usize];
const FN_63_CALLEES: &[usize] = &[4usize, 3usize, 0usize, 1usize];
const FN_64_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_64_CALLEES: &[usize] = &[4usize, 3usize, 1usize, 0usize, 1usize, 1usize];
const FN_65_GLOBALS: &[usize] = &[0usize, 1usize, 2usize];
const FN_65_CALLEES: &[usize] = &[4usize, 3usize, 3usize, 0usize, 1usize, 0usize];
const FN_66_GLOBALS: &[usize] = &[0usize, 1usize, 2usize];
const FN_66_CALLEES: &[usize] = &[4usize, 3usize, 15usize, 3usize, 0usize, 1usize, 0usize];
const FN_67_CALLEES: &[usize] = &[2usize, 1usize, 1usize, 1usize, 0usize];
const FN_68_CALLEES: &[usize] = &[1usize, 0usize, 2usize];
const FN_69_GLOBALS: &[usize] = &[0usize, 1usize, 2usize];
const FN_69_CALLEES: &[usize] = &[4usize, 10usize, 3usize, 1usize, 15usize, 0usize, 1usize, 1usize, 2usize, 2usize];
const FN_70_CALLEES: &[usize] = &[2usize, 3usize, 4usize, 1usize, 4usize, 0usize, 0usize, 7usize];
const FN_71_GLOBALS: &[usize] = &[1usize, 0usize];
const FN_71_CALLEES: &[usize] = &[4usize, 10usize, 3usize, 1usize, 14usize, 11usize];
const FN_73_CALLEES: &[usize] = &[4usize, 3usize, 8usize, 10usize, 1usize, 3usize];
const FN_74_GLOBALS: &[usize] = &[1usize, 0usize, 0usize];
const FN_74_CALLEES: &[usize] = &[3usize, 3usize, 1usize, 8usize, 10usize, 1usize, 11usize, 0usize, 18usize, 5usize];
const FN_75_GLOBALS: &[usize] = &[0usize, 1usize, 1usize];
const FN_75_CALLEES: &[usize] = &[3usize, 3usize, 1usize, 8usize, 10usize, 1usize, 3usize, 11usize, 0usize];
const FN_76_CALLEES: &[usize] = &[3usize, 1usize, 8usize, 10usize, 1usize];
const FN_77_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_77_CALLEES: &[usize] = &[10usize, 3usize, 1usize, 8usize, 1usize, 12usize, 18usize, 6usize, 14usize];
const FN_78_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_78_CALLEES: &[usize] = &[4usize, 3usize, 12usize, 18usize, 14usize, 10usize, 1usize, 3usize, 0usize];
const FN_79_CALLEES: &[usize] = &[4usize, 3usize, 3usize, 1usize, 8usize, 10usize, 1usize, 0usize, 0usize, 13usize, 5usize];
const FN_80_CALLEES: &[usize] = &[9usize, 4usize, 3usize, 10usize, 18usize, 7usize, 1usize, 1usize, 5usize, 3usize, 4usize, 6usize, 0usize, 6usize];
const FN_81_CALLEES: &[usize] = &[4usize, 3usize, 3usize, 4usize, 0usize];
const FN_82_GLOBALS: &[usize] = &[0usize];
const FN_82_CALLEES: &[usize] = &[1usize, 4usize, 3usize, 10usize, 3usize, 1usize, 0usize, 17usize, 10usize, 0usize, 2usize, 1usize, 7usize, 2usize, 5usize];
const FN_83_CALLEES: &[usize] = &[4usize, 3usize, 4usize, 2usize, 5usize];
const FN_84_CALLEES: &[usize] = &[1usize, 1usize, 3usize, 4usize, 6usize, 6usize];
const FN_85_GLOBALS: &[usize] = &[5usize, 6usize, 7usize, 8usize, 9usize, 10usize];
const FN_85_CALLEES: &[usize] = &[0usize];
const FN_86_CALLEES: &[usize] = &[1usize];
const FN_87_GLOBALS: &[usize] = &[7usize, 0usize];
const FN_87_CALLEES: &[usize] = &[2usize, 1usize];
const FN_88_GLOBALS: &[usize] = &[7usize];
const FN_88_CALLEES: &[usize] = &[20usize, 2usize, 1usize, 0usize, 2usize];
const FN_89_CALLEES: &[usize] = &[4usize, 0usize, 1usize];
const FN_90_GLOBALS: &[usize] = &[3usize, 2usize, 5usize, 4usize];
const FN_90_CALLEES: &[usize] = &[4usize, 3usize, 4usize, 0usize, 5usize, 16usize, 20usize, 2usize, 1usize, 7usize, 5usize, 9usize, 4usize, 3usize, 6usize, 0usize, 2usize];
const FN_91_CALLEES: &[usize] = &[3usize, 4usize, 17usize, 4usize, 3usize, 4usize, 0usize];
const FN_92_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_92_CALLEES: &[usize] = &[0usize, 3usize, 4usize, 0usize, 17usize, 4usize, 3usize, 0usize, 15usize, 4usize];
const FN_93_GLOBALS: &[usize] = &[0usize, 1usize, 0usize];
const FN_93_CALLEES: &[usize] = &[4usize, 3usize, 4usize, 5usize, 17usize, 3usize, 4usize, 13usize, 0usize];
const FN_94_GLOBALS: &[usize] = &[0usize, 0usize, 2usize, 1usize];
const FN_94_CALLEES: &[usize] = &[1usize, 4usize, 3usize, 4usize, 0usize, 0usize, 1usize, 17usize, 3usize, 4usize, 13usize, 15usize, 0usize, 0usize, 2usize];
const FN_95_GLOBALS: &[usize] = &[1usize, 1usize, 0usize, 0usize];
const FN_95_CALLEES: &[usize] = &[13usize, 4usize];
const FN_96_GLOBALS: &[usize] = &[1usize, 1usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize, 21usize, 4usize, 3usize, 13usize];
const FN_97_GLOBALS: &[usize] = &[6usize];
const FN_97_CALLEES: &[usize] = &[2usize, 1usize];
const FN_98_GLOBALS: &[usize] = &[6usize];
const FN_98_CALLEES: &[usize] = &[20usize, 2usize, 1usize, 0usize, 2usize];
const FN_99_GLOBALS: &[usize] = &[8usize, 9usize, 10usize];
const FN_99_CALLEES: &[usize] = &[0usize, 3usize, 4usize, 19usize, 2usize, 1usize, 21usize, 20usize, 2usize];
const FN_100_GLOBALS: &[usize] = &[0usize, 9usize, 10usize];
const FN_100_CALLEES: &[usize] = &[2usize, 1usize, 0usize, 1usize, 0usize, 2usize, 1usize, 21usize, 2usize, 20usize];
const FN_101_CALLEES: &[usize] = &[3usize, 1usize];
const FN_102_CALLEES: &[usize] = &[4usize, 6usize];
const FN_103_CALLEES: &[usize] = &[4usize, 3usize];
const FN_104_CALLEES: &[usize] = &[4usize, 3usize];
const FN_105_CALLEES: &[usize] = &[4usize, 3usize];
const FN_106_CALLEES: &[usize] = &[4usize, 1usize, 0usize];
const FN_107_CALLEES: &[usize] = &[4usize, 3usize];
const FN_108_CALLEES: &[usize] = &[4usize, 3usize, 26usize];
const FN_109_CALLEES: &[usize] = &[4usize, 3usize];
const FN_110_CALLEES: &[usize] = &[9usize, 4usize, 3usize];
const FN_111_CALLEES: &[usize] = &[3usize];
const FN_112_CALLEES: &[usize] = &[3usize];
const FN_113_CALLEES: &[usize] = &[4usize, 3usize, 3usize, 0usize, 1usize, 0usize, 4usize, 5usize];
const FN_114_GLOBALS: &[usize] = &[0usize];
const FN_114_CALLEES: &[usize] = &[21usize, 4usize, 3usize, 3usize, 0usize, 1usize, 0usize, 6usize, 1usize, 4usize, 0usize, 23usize, 16usize, 5usize];
const FN_115_GLOBALS: &[usize] = &[0usize];
const FN_115_CALLEES: &[usize] = &[1usize, 4usize, 4usize, 3usize, 29usize, 27usize, 22usize, 23usize, 24usize, 3usize, 5usize, 0usize, 22usize, 8usize];
const FN_116_GLOBALS: &[usize] = &[0usize];
const FN_116_CALLEES: &[usize] = &[1usize, 4usize, 22usize, 23usize, 24usize, 25usize, 4usize, 3usize, 5usize, 0usize, 23usize];
const FN_117_GLOBALS: &[usize] = &[0usize];
const FN_117_CALLEES: &[usize] = &[21usize, 4usize, 3usize, 3usize, 0usize, 1usize, 0usize, 6usize, 0usize, 5usize, 4usize, 5usize, 0usize, 5usize, 1usize];
const FN_118_GLOBALS: &[usize] = &[0usize];
const FN_118_CALLEES: &[usize] = &[4usize, 3usize, 0usize, 23usize];
const FN_119_CALLEES: &[usize] = &[18usize, 4usize, 3usize, 0usize, 3usize, 0usize];
const FN_120_CALLEES: &[usize] = &[3usize, 4usize, 0usize, 19usize, 2usize, 1usize, 0usize, 1usize, 21usize, 0usize, 3usize, 2usize];
const FN_121_CALLEES: &[usize] = &[0usize, 2usize, 1usize, 1usize, 0usize, 2usize];
const FN_122_CALLEES: &[usize] = &[0usize, 2usize];
const FN_123_CALLEES: &[usize] = &[2usize, 1usize, 3usize, 2usize, 1usize, 4usize, 5usize, 0usize, 1usize, 0usize];
const FN_124_CALLEES: &[usize] = &[2usize, 1usize, 1usize, 3usize, 7usize, 30usize, 2usize, 4usize, 31usize, 4usize, 2usize, 0usize, 1usize, 2usize];
const FN_125_GLOBALS: &[usize] = &[0usize];
const FN_125_CALLEES: &[usize] = &[0usize, 2usize, 1usize, 6usize, 2usize, 4usize, 12usize, 3usize, 0usize, 23usize, 29usize, 9usize, 4usize, 3usize];
const FN_126_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_126_CALLEES: &[usize] = &[15usize, 4usize, 1usize, 0usize, 1usize, 1usize];
const FN_127_GLOBALS: &[usize] = &[0usize];
const FN_127_CALLEES: &[usize] = &[0usize, 2usize, 1usize, 2usize, 5usize, 33usize, 7usize, 1usize];
const FN_128_GLOBALS: &[usize] = &[0usize];
const FN_128_CALLEES: &[usize] = &[0usize, 2usize, 1usize, 2usize, 5usize, 33usize, 7usize, 1usize];
const FN_129_GLOBALS: &[usize] = &[0usize, 1usize, 2usize];
const FN_129_CALLEES: &[usize] = &[4usize, 10usize, 3usize, 1usize, 0usize, 1usize, 17usize, 10usize, 2usize, 14usize, 11usize, 5usize, 4usize, 7usize, 0usize, 3usize];
const FN_130_GLOBALS: &[usize] = &[2usize];
const FN_130_CALLEES: &[usize] = &[4usize, 1usize, 10usize, 9usize, 2usize, 2usize];
const FN_131_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_131_CALLEES: &[usize] = &[4usize, 10usize, 3usize, 12usize, 18usize, 14usize];
const FN_132_GLOBALS: &[usize] = &[1usize, 0usize];
const FN_132_CALLEES: &[usize] = &[9usize, 4usize, 3usize, 1usize, 9usize, 10usize, 17usize, 1usize, 0usize, 14usize, 0usize, 2usize, 34usize, 5usize, 2usize, 13usize, 7usize, 3usize, 4usize];
const FN_133_CALLEES: &[usize] = &[2usize, 1usize, 0usize, 1usize, 1usize, 1usize];
const FN_134_GLOBALS: &[usize] = &[0usize];
const FN_134_CALLEES: &[usize] = &[10usize, 32usize, 1usize, 4usize, 0usize, 0usize, 0usize, 2usize, 1usize, 2usize, 4usize, 3usize, 1usize, 6usize, 9usize, 7usize, 0usize, 1usize, 0usize, 1usize, 2usize, 35usize, 3usize, 3usize, 5usize, 0usize, 19usize];
const FN_135_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 2usize, 1usize, 0usize, 2usize, 5usize, 17usize, 4usize];
const FN_136_GLOBALS: &[usize] = &[0usize];
const FN_136_CALLEES: &[usize] = &[1usize, 0usize, 8usize, 10usize, 6usize, 9usize, 4usize, 3usize, 2usize, 4usize, 7usize, 0usize, 1usize, 2usize, 1usize, 1usize, 5usize, 2usize, 0usize, 3usize];
const FN_137_GLOBALS: &[usize] = &[0usize, 1usize];
const FN_137_CALLEES: &[usize] = &[1usize, 3usize, 0usize, 2usize, 1usize, 4usize, 0usize, 1usize, 1usize, 2usize, 2usize, 0usize, 0usize, 11usize, 36usize, 0usize, 2usize];
const FN_138_CALLEES: &[usize] = &[2usize, 0usize, 1usize, 1usize, 4usize, 0usize, 1usize, 3usize, 2usize, 2usize, 0usize];
const FN_139_CALLEES: &[usize] = &[1usize, 0usize, 3usize, 5usize, 0usize, 4usize, 0usize, 1usize, 1usize, 0usize, 2usize, 1usize, 3usize, 0usize, 0usize];
const FN_140_CALLEES: &[usize] = &[2usize, 38usize, 0usize, 1usize, 1usize, 4usize, 0usize, 1usize, 0usize, 1usize, 2usize, 25usize];
const FN_141_CALLEES: &[usize] = &[2usize, 38usize, 1usize, 0usize, 2usize, 1usize, 3usize, 25usize];
const FN_142_CALLEES: &[usize] = &[4usize, 0usize, 1usize, 1usize, 1usize];
const FN_143_CALLEES: &[usize] = &[35usize, 2usize, 3usize, 1usize, 0usize, 15usize, 5usize];
const FN_144_CALLEES: &[usize] = &[1usize, 0usize];
const FN_145_CALLEES: &[usize] = &[1usize, 4usize, 0usize, 1usize, 1usize, 0usize, 6usize];
const FN_146_CALLEES: &[usize] = &[2usize, 38usize, 1usize, 1usize, 2usize, 0usize, 0usize, 0usize];
const FN_147_CALLEES: &[usize] = &[0usize, 2usize, 1usize, 8usize, 19usize, 26usize, 3usize, 1usize, 0usize, 27usize, 38usize, 0usize, 4usize, 3usize, 5usize];
const FN_148_GLOBALS: &[usize] = &[0usize];
const FN_148_CALLEES: &[usize] = &[3usize, 4usize, 0usize, 4usize, 3usize, 1usize, 0usize, 2usize, 1usize, 2usize, 0usize, 5usize, 27usize, 28usize, 5usize, 4usize, 0usize, 7usize, 2usize, 0usize, 1usize];
const FN_149_CALLEES: &[usize] = &[10usize, 3usize];
const FN_150_GLOBALS: &[usize] = &[0usize, 1usize, 0usize, 1usize];
const FN_150_CALLEES: &[usize] = &[6usize, 4usize, 9usize, 4usize, 3usize, 10usize, 18usize, 14usize, 12usize, 17usize, 1usize, 0usize, 12usize, 0usize, 11usize];
const FN_151_CALLEES: &[usize] = &[5usize];
const FN_152_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 0usize, 1usize, 0usize, 1usize];
const FN_152_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 4usize, 41usize, 4usize, 10usize, 3usize, 11usize, 2usize, 0usize, 9usize, 5usize, 24usize, 0usize, 37usize, 2usize, 10usize, 39usize, 11usize, 40usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_a87178a7e055, step: None, globals: &[], callees: FN_145_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d74503624918, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_d1d58eb8461d, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_46292::ChunkFns::f_1353e7fb6779, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_61de03433f88, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_262814c81028, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_0a4e25174737, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_e0ebf07f7199, step: None, globals: &[], callees: FN_144_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_894e5329f93a, step: None, globals: &[], callees: FN_30_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_37bb1bbe362f, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_f7a9ff8bb777, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_17318b90676d, step: None, globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_449247900311, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_9696099b7457, step: None, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_186b5ee8319b, step: None, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_3e7feb35c438, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_c0b6c9c1715a, step: None, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_f2b51efa0696, step: None, globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_10bc49daf697, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_503f7df8d814, step: None, globals: &[], callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_90ace59a063b, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_883852e7441a, step: None, globals: &[], callees: FN_149_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_88cb85784892, step: None, globals: &[], callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_e7a4044f0d2b, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_6c67ad570adb, step: None, globals: &[], callees: FN_120_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_35b7c50ecb12, step: None, globals: &[], callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d2638538dd5c, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_659255fc8c6c, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_820ed94ec3e5, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_5c20a84a1985, step: None, globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_5c20a84a1985, step: None, globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_5c20a84a1985, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_925679f2bb59, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_a002c72757cb, step: None, globals: FN_44_GLOBALS, callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_8956c07c7369, step: None, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_a442e902e3ea, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_60696d2fceea, step: None, globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_fe0754cec4f3, step: None, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_d4072717090d, step: None, globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_7fa0d3cf52e5, step: None, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_f1e8b75cd721, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_257f99a3c41a, step: None, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_46292::ChunkFns::f_11bead3a256d, step: None, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_e9d2d8666edf, step: None, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_a6eee2dc3299, step: None, globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_bd7680981515, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_b3b10d8aab81, step: None, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_d51383e081a3, step: None, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_325569c755ee, step: None, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_c6a173a1d1ca, step: None, globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_f3a3ce40eb74, step: None, globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_6bcbe9dc076f, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_1d1d0353d074, step: None, globals: &[], callees: FN_146_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_a852e5bb1f92, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_1c75fb93c425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_547390343290, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fa53cbc8b8e2, step: None, globals: &[], callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_79292::ChunkFns::f_fd23c86481e8, step: None, globals: &[], callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_ed6f69cce872, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_1ce7ac23a9fa, step: None, globals: &[], callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_b220e7cd5de3, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_bd04fb6a1178, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_2a44d2dc8742, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_8fb337afc2bf, step: None, globals: &[], callees: FN_142_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_e7c7ee7f0784, step: None, globals: &[], callees: FN_52_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_1bab24149a88, step: None, globals: &[], callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_b75ad06ae99b, step: None, globals: &[], callees: FN_38_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_60e2acefc535, step: None, globals: &[], callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_add7abca2ba9, step: None, globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_215814e90476, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_6c61a1283620, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_39cc366f3d86, step: None, globals: FN_46_GLOBALS, callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_ff205126c5b3, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_78cb8a7383e4, step: None, globals: &[], callees: FN_51_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_a70343c562c9, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85900_45092::ChunkFns::f_e77bc9ee5bb2, step: None, globals: &[], callees: FN_48_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_66405653e118, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_d75d23feed4c, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_79292::ChunkFns::f_28c9f00dfafe, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_3f963d057095, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_bd7805e04efc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_f59c6d74029b, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_34024b523062, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_3f920f0e5fe8, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_d8e831336501, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_c85c77e6ded8, step: None, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_65df52fbc857, step: None, globals: &[], callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_6ad6e7f6f67b, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_e646c27acfd7, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_5c3607b4a970, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_dfc63e6304b7, step: None, globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_37181809b870, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_92614dd50239, step: None, globals: &[], callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_1b0e1d58f712, step: None, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_45fcf68d9292, step: None, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_4352f3ea4ace, step: None, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_de8df551b686, step: None, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_9f467627981a, step: None, globals: &[], callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_13188cb9b341, step: None, globals: &[], callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_6619a6d54b75, step: None, globals: &[], callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_6d91d96c450f, step: None, globals: &[], callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_06330d20f7f1, step: None, globals: &[], callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_c2c998a8cb68, step: None, globals: &[], callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_95e09610b16c, step: None, globals: &[], callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_8018d7e56148, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_7f28941f43f8, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_8390b4b75b80, step: None, globals: &[], callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_a0a8a6920e04, step: None, globals: &[], callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_46292::ChunkFns::f_d79158cc99c4, step: None, globals: &[], callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_d0e2e5561c0e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_ec9ba05939aa, step: None, globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_4e5230db4983, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_2d3e09934130, step: None, globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_df2ea571bdec, step: None, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_2edd68144a0c, step: None, globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_cb42480d8589, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_83d0b14ac9f1, step: None, globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_6dea24574d76, step: None, globals: &[], callees: FN_151_CALLEES },
];

static BOUND_SIG_P_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_f37193ec31e3, step: None, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_026efca2450e, step: None, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
];

static BOUND_SIG_P_I64_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_i32_ret_void { func: ctb_wasm_sub_85900_45992::ChunkFns::f_ad8e3cfc6c8e, step: None, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_void { func: ctb_wasm_sub_85900_45992::ChunkFns::f_8a2ee3953f4d, step: None, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
];

static BOUND_SIG_P_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_c68f44f3b596, step: None, globals: &[], callees: FN_80_CALLEES },
];

static BOUND_SIG_P_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_f401a8b366e8, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_5b6f12a91d13, step: None, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_3e956a9e1ebc, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
];

static BOUND_SIG_P_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_6290ff0081a6, step: None, globals: FN_40_GLOBALS, callees: &[] },
];

static BOUND_SIG_P_I64_I64_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_b5aef7854c3d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_f5cbc0bd8fa7, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_eec8fcd34bde, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_330cdfcd1a30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_926487e02816, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_7bcff9c832c7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_2fe50d405806, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_64c27fa78836, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_9310fb8755d6, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_b161fbe097e5, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_b449eb43339b, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_53a03066d8de, step: None, globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_382e2d48dc77, step: None, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_8a7a00934276, step: None, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_4f9af912dedf, step: None, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_60e4c6292350, step: None, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_2aaf78cddc58, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_b511e3779b36, step: None, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_239857a26fba, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_aa48945b352a, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_b74d2e13da93, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45992::ChunkFns::f_452dfe196243, step: None, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85900_45092_1::ChunkFns::f_0f08d36a68fa, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i64 { func: ctb_wasm_sub_85900_45092::ChunkFns::f_fe24ac9c6c03, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85900_45992::ChunkFns::f_3356a557a5ac, step: None, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_i64_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_I64_I64_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I64_I32_I32_I32_RET_I32,
    sig_p_i64_i32_i32_ret_void: BOUND_SIG_P_I64_I32_I32_RET_VOID,
    sig_p_i64_i32_ret_void: BOUND_SIG_P_I64_I32_RET_VOID,
    sig_p_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i64_i64_i32_ret_i32: BOUND_SIG_P_I64_I64_I32_RET_I32,
    sig_p_i64_i64_i32_ret_i64: BOUND_SIG_P_I64_I64_I32_RET_I64,
    sig_p_i64_i64_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_i64: BOUND_SIG_P_UNIT_RET_I64,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (2229907u128, [0xad, 0x80, 0x1d, 0x54, 0x3a, 0x94, 0x62, 0x36, 0x9d, 0xc1, 0x0d, 0xfe, 0x2b, 0x0c, 0x86, 0x7c, 0xd7, 0x67, 0x4c, 0x13, 0x38, 0x38, 0xc8, 0x98, 0xe5, 0x40, 0xca, 0xe0, 0x63, 0x1e, 0xc7, 0x18]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85900_46292/f1683@l8590053876",
    accounting_version: 2u32,
    wasm_sha256: [0x18, 0x8a, 0x94, 0x9e, 0x7f, 0x55, 0xa4, 0xcc, 0xc0, 0x16, 0x53, 0x52, 0x1c, 0x44, 0x9d, 0x10, 0x2e, 0x97, 0xe8, 0xa0, 0xb3, 0xe0, 0x24, 0x5b, 0x57, 0xc8, 0xa2, 0xe7, 0x59, 0x2c, 0xe2, 0xdf],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 256i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i64 = 0i64;
    let g5: i64 = 0i64;
    let g6: i32 = 0i32;
    let g7: i64 = 0i64;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.heap_ptr = g0;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g1, g2, g3, g6, g8, g9, g10, g11, g12, g13, g14];
    vm.globals_i64 = vec![g4, g5, g7];
    Box::new(SubstituteInstance { vm })
}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "__heap_ptr" => Some(self.vm.heap_ptr),
            "ret_i32_a" => self.vm.globals_i32.get(0usize).copied(),
            "ret_i32_b" => self.vm.globals_i32.get(1usize).copied(),
            "ret_i32_c" => self.vm.globals_i32.get(2usize).copied(),
            "has_pin" => self.vm.globals_i32.get(3usize).copied(),
            "err_toks" => self.vm.globals_i32.get(4usize).copied(),
            "raw_cache_buckets" => self.vm.globals_i32.get(5usize).copied(),
            "act_memo_buckets" => self.vm.globals_i32.get(6usize).copied(),
            "node_verb_buckets" => self.vm.globals_i32.get(7usize).copied(),
            "rev_tables_loaded" => self.vm.globals_i32.get(8usize).copied(),
            "sup_target_buckets" => self.vm.globals_i32.get(9usize).copied(),
            "ret_target_buckets" => self.vm.globals_i32.get(10usize).copied(),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            "ret_i64_lo" => self.vm.globals_i64.get(0usize).copied(),
            "ret_i64_hi" => self.vm.globals_i64.get(1usize).copied(),
            "pin_id" => self.vm.globals_i64.get(2usize).copied(),
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, val: i32) -> bool {
        self.vm.heap_ptr = val;
        true
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 2usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

