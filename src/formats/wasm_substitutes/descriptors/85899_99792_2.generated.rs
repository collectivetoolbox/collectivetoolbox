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

//! Generated native Rust WebAssembly substitute descriptors `85899_99792_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[102usize];
const FN_1_CALLEES: &[usize] = &[0usize, 102usize];
const FN_2_CALLEES: &[usize] = &[0usize, 102usize];
const FN_3_CALLEES: &[usize] = &[0usize, 102usize];
const FN_4_CALLEES: &[usize] = &[0usize, 102usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 102usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 102usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 3usize, 102usize];
const FN_12_CALLEES: &[usize] = &[0usize, 116usize];
const FN_13_CALLEES: &[usize] = &[0usize, 116usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 102usize];
const FN_19_CALLEES: &[usize] = &[0usize, 102usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 102usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 116usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 102usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 102usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 102usize];
const FN_29_CALLEES: &[usize] = &[0usize, 102usize];
const FN_30_CALLEES: &[usize] = &[0usize, 102usize];
const FN_31_CALLEES: &[usize] = &[0usize, 102usize];
const FN_32_CALLEES: &[usize] = &[0usize, 102usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 117usize, 0usize, 102usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 1usize, 102usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 102usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 102usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 117usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 117usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 118usize];
const FN_40_CALLEES: &[usize] = &[0usize, 118usize];
const FN_41_CALLEES: &[usize] = &[0usize, 118usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 117usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 117usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 116usize, 102usize, 2usize, 103usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 119usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize];
const FN_57_CALLEES: &[usize] = &[0usize, 102usize];
const FN_58_CALLEES: &[usize] = &[0usize, 102usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_62_CALLEES: &[usize] = &[0usize, 102usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 117usize, 118usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 120usize, 0usize, 117usize, 118usize, 13usize, 9usize, 20usize, 104usize, 121usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 105usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 105usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 26usize, 122usize, 1usize, 123usize, 124usize, 125usize, 0usize, 19usize, 17usize, 120usize, 118usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 122usize, 102usize, 14usize, 126usize, 127usize, 124usize, 1usize, 0usize, 105usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 102usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 102usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 26usize, 16usize, 19usize, 20usize, 105usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 105usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 116usize, 14usize, 15usize, 102usize, 13usize, 14usize, 14usize, 10usize, 118usize, 15usize, 20usize, 2usize, 27usize, 105usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 26usize, 125usize, 118usize, 121usize, 2usize, 105usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 28usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 28usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 9usize, 1usize, 105usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 102usize, 28usize, 19usize, 13usize, 105usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 20usize, 21usize, 9usize, 105usize, 117usize, 104usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 102usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 1usize, 5usize, 29usize, 9usize, 105usize, 117usize, 104usize, 121usize, 125usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 26usize, 122usize, 123usize, 124usize, 125usize];
const FN_92_CALLEES: &[usize] = &[0usize, 102usize, 3usize, 128usize, 129usize, 9usize, 26usize, 17usize, 0usize, 105usize];
const FN_93_CALLEES: &[usize] = &[0usize, 102usize];
const FN_94_CALLEES: &[usize] = &[0usize, 102usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 102usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 102usize];
const FN_100_CALLEES: &[usize] = &[0usize, 102usize];
const FN_101_CALLEES: &[usize] = &[0usize, 102usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 102usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 102usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 102usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 102usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 102usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_109_CALLEES: &[usize] = &[0usize, 130usize];
const FN_110_CALLEES: &[usize] = &[0usize, 130usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[16usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 130usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 130usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 102usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 102usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 102usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 102usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 102usize];
const FN_132_CALLEES: &[usize] = &[0usize, 102usize];
const FN_133_CALLEES: &[usize] = &[0usize, 102usize];
const FN_134_CALLEES: &[usize] = &[0usize, 102usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 102usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 102usize, 0usize, 117usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 130usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 29usize, 4usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 102usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 102usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 102usize, 29usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 102usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 102usize, 0usize, 116usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 27usize, 1usize, 10usize, 1usize, 0usize, 15usize, 105usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 29usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 106usize];
const FN_172_CALLEES: &[usize] = &[0usize, 131usize];
const FN_173_CALLEES: &[usize] = &[0usize, 131usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 102usize];
const FN_179_CALLEES: &[usize] = &[0usize, 102usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 29usize, 10usize, 15usize, 0usize, 105usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 29usize, 1usize, 2usize, 10usize, 15usize, 105usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 30usize, 29usize, 27usize, 0usize, 10usize, 1usize, 0usize, 105usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 27usize, 2usize, 29usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 102usize, 29usize, 30usize, 2usize, 1usize, 10usize, 1usize, 105usize, 53usize, 1usize, 117usize, 0usize, 0usize, 133usize, 27usize, 134usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 102usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 13usize];
const FN_202_CALLEES: &[usize] = &[0usize, 28usize, 102usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 5usize, 102usize];
const FN_204_CALLEES: &[usize] = &[0usize, 102usize, 13usize, 28usize, 14usize, 1usize, 105usize, 2usize, 5usize, 135usize];
const FN_205_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 0usize, 1usize, 13usize, 16usize, 28usize, 105usize];
const FN_206_CALLEES: &[usize] = &[0usize, 12usize];
const FN_207_CALLEES: &[usize] = &[0usize, 19usize];
const FN_208_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 1usize, 28usize, 19usize];
const FN_209_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 1usize, 8usize];
const FN_210_GLOBALS: &[usize] = &[5usize];
const FN_210_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 102usize, 14usize, 2usize, 5usize, 16usize, 105usize];
const FN_211_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 14usize, 14usize, 2usize, 5usize, 16usize, 105usize];
const FN_212_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 5usize, 14usize, 8usize, 102usize, 105usize];
const FN_213_CALLEES: &[usize] = &[0usize, 28usize, 1usize, 13usize, 16usize, 105usize];
const FN_214_CALLEES: &[usize] = &[0usize, 76usize, 13usize, 2usize, 1usize, 14usize, 105usize, 1usize, 5usize, 137usize, 102usize];
const FN_215_CALLEES: &[usize] = &[0usize, 104usize];
const FN_216_CALLEES: &[usize] = &[0usize];
const FN_217_GLOBALS: &[usize] = &[5usize];
const FN_217_CALLEES: &[usize] = &[0usize, 23usize, 107usize, 24usize, 102usize, 74usize];
const FN_218_CALLEES: &[usize] = &[0usize, 107usize];
const FN_219_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 28usize, 19usize, 1usize, 73usize, 0usize, 0usize, 2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 24usize, 98usize, 23usize];
const FN_221_CALLEES: &[usize] = &[0usize, 2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_225_CALLEES: &[usize] = &[0usize, 102usize];
const FN_226_CALLEES: &[usize] = &[0usize, 102usize];
const FN_227_CALLEES: &[usize] = &[0usize, 102usize];
const FN_228_CALLEES: &[usize] = &[0usize, 0usize, 102usize, 1usize, 0usize];
const FN_229_CALLEES: &[usize] = &[0usize, 102usize, 1usize];
const FN_230_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_231_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize];
const FN_233_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_234_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_235_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_236_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_237_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_239_CALLEES: &[usize] = &[0usize, 102usize, 9usize, 11usize, 138usize, 13usize, 2usize, 31usize, 105usize];
const FN_240_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 102usize, 8usize, 128usize];
const FN_241_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 28usize, 11usize, 0usize, 1usize, 105usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 28usize, 39usize, 16usize, 1usize];
const FN_243_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize];
const FN_244_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 102usize];
const FN_245_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 0usize, 102usize, 1usize, 2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 102usize];
const FN_247_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 11usize, 0usize, 102usize, 2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 102usize];
const FN_249_CALLEES: &[usize] = &[0usize, 0usize, 28usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 105usize, 102usize];
const FN_250_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 20usize, 19usize];
const FN_251_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 2usize, 16usize];
const FN_252_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 1usize, 20usize, 21usize, 81usize, 102usize, 19usize, 0usize, 1usize, 13usize, 2usize, 13usize, 14usize, 105usize, 12usize];
const FN_253_CALLEES: &[usize] = &[0usize, 102usize, 139usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize];
const FN_256_CALLEES: &[usize] = &[0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 1usize, 0usize];
const FN_258_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 10usize, 16usize, 11usize, 13usize, 1usize, 28usize, 19usize, 1usize, 102usize, 14usize, 0usize, 17usize, 114usize, 105usize, 2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 5usize, 6usize, 16usize, 13usize, 15usize, 2usize, 0usize, 12usize, 11usize, 10usize, 4usize, 5usize];
const FN_260_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 1usize, 14usize, 84usize, 0usize, 13usize, 12usize, 11usize, 14usize, 105usize];
const FN_262_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 105usize, 102usize];
const FN_263_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 105usize];
const FN_264_CALLEES: &[usize] = &[0usize, 136usize];
const FN_265_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 136usize, 1usize, 102usize, 14usize];
const FN_266_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_267_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 136usize, 1usize, 102usize, 14usize];
const FN_268_CALLEES: &[usize] = &[0usize, 32usize, 123usize, 1usize, 102usize, 8usize, 128usize, 14usize];
const FN_269_CALLEES: &[usize] = &[0usize, 123usize, 102usize];
const FN_270_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize];
const FN_271_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 28usize, 0usize, 4usize, 2usize, 0usize];
const FN_272_CALLEES: &[usize] = &[0usize, 123usize, 2usize, 1usize, 0usize, 28usize, 1usize, 124usize, 126usize, 127usize, 140usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 123usize, 3usize, 0usize, 1usize, 0usize, 2usize, 28usize, 0usize, 0usize, 1usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 1usize, 139usize, 127usize, 141usize, 138usize];
const FN_275_CALLEES: &[usize] = &[0usize, 127usize, 82usize, 126usize, 13usize, 123usize, 14usize, 105usize, 102usize, 0usize];
const FN_276_CALLEES: &[usize] = &[0usize, 123usize, 82usize, 28usize, 124usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 28usize, 4usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 123usize, 126usize, 127usize, 140usize, 1usize, 1usize];
const FN_279_CALLEES: &[usize] = &[0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 22usize, 102usize, 142usize, 0usize, 11usize, 16usize, 123usize, 28usize, 9usize, 105usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 0usize, 1usize];
const FN_282_CALLEES: &[usize] = &[0usize, 100usize, 115usize, 7usize, 13usize, 17usize, 0usize, 105usize, 2usize, 4usize, 102usize];
const FN_283_CALLEES: &[usize] = &[0usize, 126usize, 127usize];
const FN_284_CALLEES: &[usize] = &[0usize, 126usize, 127usize];
const FN_285_CALLEES: &[usize] = &[0usize, 123usize];
const FN_286_CALLEES: &[usize] = &[0usize, 143usize, 123usize, 28usize, 91usize, 126usize, 127usize];
const FN_287_CALLEES: &[usize] = &[0usize, 123usize, 143usize];
const FN_288_CALLEES: &[usize] = &[0usize, 123usize, 143usize];
const FN_289_CALLEES: &[usize] = &[0usize, 136usize, 2usize, 28usize, 139usize, 123usize];
const FN_290_CALLEES: &[usize] = &[0usize, 28usize, 110usize, 1usize];
const FN_291_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 112usize, 10usize, 102usize, 1usize, 2usize, 139usize, 82usize, 118usize, 123usize];
const FN_292_CALLEES: &[usize] = &[0usize, 82usize];
const FN_293_CALLEES: &[usize] = &[0usize, 123usize, 82usize, 93usize, 107usize, 28usize, 1usize, 13usize, 14usize, 105usize, 102usize, 2usize, 126usize, 127usize, 1usize, 5usize, 111usize, 3usize, 1usize, 109usize, 0usize, 124usize, 139usize, 2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 123usize];
const FN_295_CALLEES: &[usize] = &[0usize, 123usize];
const FN_296_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 0usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 94usize, 0usize, 0usize, 16usize];
const FN_298_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 94usize, 0usize];
const FN_300_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_301_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_303_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_304_CALLEES: &[usize] = &[0usize, 127usize, 123usize, 126usize];
const FN_305_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_306_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 109usize, 0usize, 127usize, 1usize, 94usize, 2usize, 0usize, 83usize, 6usize, 92usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_307_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 1usize, 127usize, 0usize, 83usize, 94usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_308_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 123usize, 83usize, 0usize, 6usize, 127usize, 0usize, 117usize, 1usize, 1usize, 2usize, 94usize, 2usize, 12usize, 95usize, 0usize, 1usize, 0usize, 3usize, 0usize, 3usize, 1usize];
const FN_309_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 28usize, 0usize];
const FN_310_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_311_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_312_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 102usize, 145usize, 0usize];
const FN_313_CALLEES: &[usize] = &[0usize, 127usize, 5usize, 123usize, 2usize, 1usize, 1usize, 28usize, 1usize, 0usize, 6usize, 102usize, 145usize, 1usize, 0usize, 0usize, 0usize, 2usize, 3usize, 124usize, 1usize, 0usize, 3usize, 126usize, 3usize, 4usize, 4usize];
const FN_314_CALLEES: &[usize] = &[0usize, 1usize, 123usize, 1usize, 3usize, 5usize, 0usize, 6usize, 1usize, 13usize, 16usize, 102usize, 14usize, 82usize, 0usize, 105usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 82usize, 102usize, 1usize, 0usize, 14usize, 105usize, 28usize, 2usize, 1usize, 8usize, 139usize, 7usize, 16usize];
const FN_316_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 28usize, 19usize, 20usize, 14usize, 21usize, 105usize];
const FN_317_CALLEES: &[usize] = &[0usize, 97usize, 89usize, 13usize, 28usize, 1usize, 5usize, 16usize, 1usize, 105usize];
const FN_318_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize, 82usize];
const FN_319_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_320_CALLEES: &[usize] = &[0usize, 123usize, 1usize, 12usize, 0usize, 0usize];
const FN_321_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 0usize, 0usize, 102usize, 1usize, 105usize, 0usize];
const FN_322_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize, 139usize, 82usize, 13usize, 14usize, 105usize];
const FN_323_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 1usize, 26usize, 126usize, 127usize, 138usize, 124usize];
const FN_324_CALLEES: &[usize] = &[0usize, 123usize, 13usize, 14usize, 105usize, 102usize, 19usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 1usize, 16usize, 13usize, 1usize, 28usize, 19usize, 11usize, 102usize, 14usize, 17usize, 0usize, 8usize, 128usize, 0usize, 114usize, 105usize, 1usize, 0usize];
const FN_327_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 23usize, 12usize, 13usize, 1usize, 17usize, 14usize, 0usize, 102usize, 105usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 1usize, 28usize, 19usize, 1usize, 11usize, 81usize, 102usize, 0usize, 16usize, 14usize, 0usize, 1usize, 105usize, 0usize];
const FN_329_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 19usize, 74usize, 28usize, 11usize, 85usize, 16usize, 13usize, 1usize, 1usize, 17usize, 14usize, 105usize, 13usize, 15usize, 2usize, 0usize, 10usize, 12usize, 2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 16usize, 11usize, 1usize, 102usize, 28usize, 19usize, 1usize, 17usize, 0usize, 1usize, 0usize, 10usize, 18usize, 24usize, 13usize, 14usize, 105usize, 2usize, 1usize];
const FN_331_CALLEES: &[usize] = &[0usize, 86usize, 17usize, 102usize, 1usize, 87usize, 88usize, 16usize, 0usize, 1usize, 0usize, 12usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 11usize, 14usize, 105usize, 25usize];
const FN_332_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 102usize, 11usize, 4usize, 6usize, 5usize, 2usize, 1usize, 12usize, 0usize, 0usize, 14usize];
const FN_333_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 11usize, 13usize, 1usize, 28usize, 19usize, 16usize, 102usize, 14usize, 105usize, 3usize, 2usize, 0usize, 0usize];
const FN_334_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 16usize, 11usize, 102usize, 14usize, 13usize, 1usize, 28usize, 19usize, 0usize, 105usize, 81usize, 17usize, 18usize];
const FN_335_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 28usize, 10usize, 139usize, 1usize, 18usize, 14usize, 102usize, 82usize, 105usize];
const FN_336_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 14usize, 1usize, 139usize];
const FN_337_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 139usize, 10usize, 1usize, 1usize, 105usize, 14usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 102usize, 1usize, 14usize, 105usize, 139usize, 1usize, 123usize, 82usize, 0usize];
const FN_339_CALLEES: &[usize] = &[0usize, 28usize, 10usize, 102usize, 32usize, 139usize, 1usize, 1usize, 123usize, 6usize, 14usize, 13usize, 105usize, 144usize, 5usize, 8usize, 128usize, 99usize, 18usize];
const FN_340_CALLEES: &[usize] = &[0usize, 129usize, 28usize, 136usize, 33usize, 1usize, 139usize];
const FN_341_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 136usize, 33usize, 1usize, 139usize, 10usize, 0usize];
const FN_342_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 33usize, 32usize, 0usize, 2usize, 1usize, 13usize, 102usize, 14usize, 105usize];
const FN_343_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 14usize, 1usize, 139usize];
const FN_344_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 16usize, 139usize, 1usize, 1usize, 105usize, 102usize, 14usize];
const FN_345_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 13usize, 1usize, 14usize, 105usize, 102usize, 145usize, 82usize, 3usize];
const FN_346_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 82usize, 92usize, 107usize, 28usize];
const FN_347_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 82usize, 90usize, 107usize, 28usize];
const FN_348_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 123usize, 82usize, 1usize, 102usize, 145usize, 111usize];
const FN_349_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize];
const FN_350_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 3usize, 0usize, 123usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 123usize, 1usize, 0usize, 1usize, 0usize, 0usize, 0usize, 94usize, 83usize, 2usize, 6usize, 0usize, 92usize, 1usize, 2usize];
const FN_352_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 1usize, 92usize, 10usize, 11usize, 0usize, 3usize];
const FN_353_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 28usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 3usize, 1usize, 0usize, 0usize];
const FN_354_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize];
const FN_355_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 28usize, 83usize, 1usize, 0usize, 6usize, 0usize, 0usize, 2usize, 12usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 14usize, 105usize, 1usize, 1usize, 6usize, 28usize, 0usize, 4usize, 139usize, 0usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 1usize, 102usize, 145usize, 13usize, 14usize, 105usize, 1usize, 0usize];
const FN_358_CALLEES: &[usize] = &[0usize, 0usize, 124usize, 28usize, 139usize, 1usize, 16usize, 1usize, 105usize, 96usize, 1usize, 0usize, 7usize, 0usize, 13usize, 1usize, 3usize, 123usize, 83usize, 14usize, 0usize, 6usize, 12usize];
const FN_359_CALLEES: &[usize] = &[0usize, 0usize, 124usize, 28usize, 2usize, 3usize, 123usize, 0usize, 110usize, 1usize, 0usize, 0usize, 10usize, 1usize, 1usize];
const FN_360_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 1usize, 1usize, 0usize, 3usize, 1usize, 3usize, 0usize, 0usize, 124usize, 0usize];
const FN_361_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 123usize, 0usize, 113usize, 16usize, 3usize, 6usize, 1usize, 1usize, 105usize, 83usize, 1usize, 0usize, 6usize, 7usize, 0usize, 1usize, 2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 12usize, 0usize, 3usize, 28usize, 1usize, 0usize, 124usize];
const FN_363_CALLEES: &[usize] = &[0usize, 123usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 28usize, 1usize, 0usize, 0usize, 0usize, 1usize, 7usize, 6usize, 102usize, 5usize, 2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 80usize];
const FN_365_CALLEES: &[usize] = &[102usize];
const FN_383_CALLEES: &[usize] = &[102usize];
const FN_393_CALLEES: &[usize] = &[102usize];
const FN_394_CALLEES: &[usize] = &[102usize];
const FN_397_CALLEES: &[usize] = &[102usize];
const FN_398_CALLEES: &[usize] = &[102usize];
const FN_400_CALLEES: &[usize] = &[102usize];
const FN_402_CALLEES: &[usize] = &[102usize];
const FN_403_CALLEES: &[usize] = &[102usize];
const FN_405_CALLEES: &[usize] = &[102usize];
const FN_410_CALLEES: &[usize] = &[102usize];
const FN_413_CALLEES: &[usize] = &[132usize];
const FN_415_CALLEES: &[usize] = &[102usize];
const FN_418_CALLEES: &[usize] = &[102usize];
const FN_419_CALLEES: &[usize] = &[136usize];
const FN_421_CALLEES: &[usize] = &[135usize];
const FN_422_CALLEES: &[usize] = &[102usize];
const FN_432_CALLEES: &[usize] = &[102usize];
const FN_433_CALLEES: &[usize] = &[102usize];
const FN_434_CALLEES: &[usize] = &[102usize];
const FN_435_CALLEES: &[usize] = &[102usize];
const FN_436_CALLEES: &[usize] = &[123usize, 144usize];
const FN_437_CALLEES: &[usize] = &[143usize];
const FN_438_CALLEES: &[usize] = &[102usize];
const FN_439_CALLEES: &[usize] = &[102usize];
const FN_440_CALLEES: &[usize] = &[102usize];
const FN_445_CALLEES: &[usize] = &[0usize, 102usize, 101usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb2cd107b2d7, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_92a5ea52efc9, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eeb15bbcd44, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eeb15bbcd44_step), globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5b572b22a427, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d67e0424201a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_d67e0424201a_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_363_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c37387f687ba, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_348_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_343_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_266_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_37bffad2129b, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_07db18e06fe5, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_07db18e06fe5_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3c5be423beb1, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3c5be423beb1_step), globals: &[], callees: FN_345_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_331_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_238_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fe209c5586cd, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2aaeae48a362, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_922803e8dfe8, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3804ae0acb15, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b0e7b74973a2, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05e1f60998d4, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8adec88d2a0e, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30e5d26495ad, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e0bfecc4511c, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c37e22d5ea9, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5a859c017e0a, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_73cf63cf5de4, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8efe510c511d, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_433_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_436_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_438_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_440_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0fdec65bc44b, step: None, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2da8bf2f6b67, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_321_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_418_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4a9f3ea0864c, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac_step), globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_99cbcc266eb4, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_432_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1eeea372d6b1, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a5b67704aaef, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_66006b659e6a, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3e24d6682e9c, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d138fcd4188e, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e496e861a778, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ccdb77462f68, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4526cf51de46, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_422_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_439_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_434_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_435_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_445_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_RET_I32,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (2229905u128, [0xe1, 0xb6, 0xe3, 0x03, 0x53, 0x4d, 0x36, 0xad, 0x5c, 0xcc, 0xc6, 0xc3, 0xc6, 0xce, 0x02, 0x52, 0x2d, 0xa8, 0xfb, 0x36, 0xb1, 0x18, 0x5c, 0x2a, 0x89, 0xe0, 0xb3, 0xe5, 0x2b, 0xb8, 0x5a, 0x12]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590015085",
    accounting_version: 2u32,
    wasm_sha256: [0xe8, 0x31, 0xdd, 0xc1, 0x45, 0x29, 0x00, 0x73, 0xa7, 0x56, 0xcc, 0x66, 0xfc, 0xff, 0x96, 0xf0, 0xf1, 0x8d, 0xa4, 0x29, 0xa3, 0x24, 0x56, 0x1f, 0xc3, 0x83, 0x7b, 0xb9, 0xd9, 0xd7, 0xbd, 0x93],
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
    let g24: i32 = 256i32;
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
    vm.heap_ptr = g24;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23];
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
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[102usize];
const FN_1_CALLEES: &[usize] = &[0usize, 102usize];
const FN_2_CALLEES: &[usize] = &[0usize, 102usize];
const FN_3_CALLEES: &[usize] = &[0usize, 102usize];
const FN_4_CALLEES: &[usize] = &[0usize, 102usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 102usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 102usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 3usize, 102usize];
const FN_12_CALLEES: &[usize] = &[0usize, 116usize];
const FN_13_CALLEES: &[usize] = &[0usize, 116usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 102usize];
const FN_19_CALLEES: &[usize] = &[0usize, 102usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 102usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 116usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 102usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 102usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 102usize];
const FN_29_CALLEES: &[usize] = &[0usize, 102usize];
const FN_30_CALLEES: &[usize] = &[0usize, 102usize];
const FN_31_CALLEES: &[usize] = &[0usize, 102usize];
const FN_32_CALLEES: &[usize] = &[0usize, 102usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 117usize, 0usize, 102usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 1usize, 102usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 102usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 102usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 117usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 117usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 118usize];
const FN_40_CALLEES: &[usize] = &[0usize, 118usize];
const FN_41_CALLEES: &[usize] = &[0usize, 118usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 117usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 117usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 116usize, 102usize, 2usize, 103usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 119usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize];
const FN_57_CALLEES: &[usize] = &[0usize, 102usize];
const FN_58_CALLEES: &[usize] = &[0usize, 102usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_62_CALLEES: &[usize] = &[0usize, 102usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 117usize, 118usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 120usize, 0usize, 117usize, 118usize, 13usize, 9usize, 20usize, 104usize, 121usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 105usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 105usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 26usize, 122usize, 1usize, 123usize, 124usize, 125usize, 0usize, 19usize, 17usize, 120usize, 118usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 122usize, 102usize, 14usize, 126usize, 127usize, 124usize, 1usize, 0usize, 105usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 102usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 102usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 26usize, 16usize, 19usize, 20usize, 105usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 105usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 116usize, 14usize, 15usize, 102usize, 13usize, 14usize, 14usize, 10usize, 118usize, 15usize, 20usize, 2usize, 27usize, 105usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 26usize, 125usize, 118usize, 121usize, 2usize, 105usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 28usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 28usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 9usize, 1usize, 105usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 102usize, 28usize, 19usize, 13usize, 105usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 20usize, 21usize, 9usize, 105usize, 117usize, 104usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 102usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 1usize, 5usize, 29usize, 9usize, 105usize, 117usize, 104usize, 121usize, 125usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 26usize, 122usize, 123usize, 124usize, 125usize];
const FN_92_CALLEES: &[usize] = &[0usize, 102usize, 3usize, 128usize, 129usize, 9usize, 26usize, 17usize, 0usize, 105usize];
const FN_93_CALLEES: &[usize] = &[0usize, 102usize];
const FN_94_CALLEES: &[usize] = &[0usize, 102usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 102usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 102usize];
const FN_100_CALLEES: &[usize] = &[0usize, 102usize];
const FN_101_CALLEES: &[usize] = &[0usize, 102usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 102usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 102usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 102usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 102usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 102usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_109_CALLEES: &[usize] = &[0usize, 130usize];
const FN_110_CALLEES: &[usize] = &[0usize, 130usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[16usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 130usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 130usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 102usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 102usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 102usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 102usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 102usize];
const FN_132_CALLEES: &[usize] = &[0usize, 102usize];
const FN_133_CALLEES: &[usize] = &[0usize, 102usize];
const FN_134_CALLEES: &[usize] = &[0usize, 102usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 102usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 102usize, 0usize, 117usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 130usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 29usize, 4usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 102usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 102usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 102usize, 29usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 102usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 102usize, 0usize, 116usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 27usize, 1usize, 10usize, 1usize, 0usize, 15usize, 105usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 29usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 106usize];
const FN_172_CALLEES: &[usize] = &[0usize, 131usize];
const FN_173_CALLEES: &[usize] = &[0usize, 131usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 102usize];
const FN_179_CALLEES: &[usize] = &[0usize, 102usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 29usize, 10usize, 15usize, 0usize, 105usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 29usize, 1usize, 2usize, 10usize, 15usize, 105usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 30usize, 29usize, 27usize, 0usize, 10usize, 1usize, 0usize, 105usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 27usize, 2usize, 29usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 102usize, 29usize, 30usize, 2usize, 1usize, 10usize, 1usize, 105usize, 53usize, 1usize, 117usize, 0usize, 0usize, 133usize, 27usize, 134usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 102usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 13usize];
const FN_202_CALLEES: &[usize] = &[0usize, 28usize, 102usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 5usize, 102usize];
const FN_204_CALLEES: &[usize] = &[0usize, 102usize, 13usize, 28usize, 14usize, 1usize, 105usize, 2usize, 5usize, 135usize];
const FN_205_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 0usize, 1usize, 13usize, 16usize, 28usize, 105usize];
const FN_206_CALLEES: &[usize] = &[0usize, 12usize];
const FN_207_CALLEES: &[usize] = &[0usize, 19usize];
const FN_208_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 1usize, 28usize, 19usize];
const FN_209_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 1usize, 8usize];
const FN_210_GLOBALS: &[usize] = &[5usize];
const FN_210_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 102usize, 14usize, 2usize, 5usize, 16usize, 105usize];
const FN_211_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 14usize, 14usize, 2usize, 5usize, 16usize, 105usize];
const FN_212_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 5usize, 14usize, 8usize, 102usize, 105usize];
const FN_213_CALLEES: &[usize] = &[0usize, 28usize, 1usize, 13usize, 16usize, 105usize];
const FN_214_CALLEES: &[usize] = &[0usize, 76usize, 13usize, 2usize, 1usize, 14usize, 105usize, 1usize, 5usize, 137usize, 102usize];
const FN_215_CALLEES: &[usize] = &[0usize, 104usize];
const FN_216_CALLEES: &[usize] = &[0usize];
const FN_217_GLOBALS: &[usize] = &[5usize];
const FN_217_CALLEES: &[usize] = &[0usize, 23usize, 107usize, 24usize, 102usize, 74usize];
const FN_218_CALLEES: &[usize] = &[0usize, 107usize];
const FN_219_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 28usize, 19usize, 1usize, 73usize, 0usize, 0usize, 2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 24usize, 98usize, 23usize];
const FN_221_CALLEES: &[usize] = &[0usize, 2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_225_CALLEES: &[usize] = &[0usize, 102usize];
const FN_226_CALLEES: &[usize] = &[0usize, 102usize];
const FN_227_CALLEES: &[usize] = &[0usize, 102usize];
const FN_228_CALLEES: &[usize] = &[0usize, 0usize, 102usize, 1usize, 0usize];
const FN_229_CALLEES: &[usize] = &[0usize, 102usize, 1usize];
const FN_230_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_231_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize];
const FN_233_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_234_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_235_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_236_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_237_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_239_CALLEES: &[usize] = &[0usize, 102usize, 9usize, 11usize, 138usize, 13usize, 2usize, 31usize, 105usize];
const FN_240_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 102usize, 8usize, 128usize];
const FN_241_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 28usize, 11usize, 0usize, 1usize, 105usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 28usize, 39usize, 16usize, 1usize];
const FN_243_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize];
const FN_244_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 102usize];
const FN_245_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 0usize, 102usize, 1usize, 2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 102usize];
const FN_247_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 11usize, 0usize, 102usize, 2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 102usize];
const FN_249_CALLEES: &[usize] = &[0usize, 0usize, 28usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 105usize, 102usize];
const FN_250_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 20usize, 19usize];
const FN_251_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 2usize, 16usize];
const FN_252_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 1usize, 20usize, 21usize, 81usize, 102usize, 19usize, 0usize, 1usize, 13usize, 2usize, 13usize, 14usize, 105usize, 12usize];
const FN_253_CALLEES: &[usize] = &[0usize, 102usize, 139usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize];
const FN_256_CALLEES: &[usize] = &[0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 1usize, 0usize];
const FN_258_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 10usize, 16usize, 11usize, 13usize, 1usize, 28usize, 19usize, 1usize, 102usize, 14usize, 0usize, 17usize, 114usize, 105usize, 2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 5usize, 6usize, 16usize, 13usize, 15usize, 2usize, 0usize, 12usize, 11usize, 10usize, 4usize, 5usize];
const FN_260_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 1usize, 14usize, 84usize, 0usize, 13usize, 12usize, 11usize, 14usize, 105usize];
const FN_262_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 105usize, 102usize];
const FN_263_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 105usize];
const FN_264_CALLEES: &[usize] = &[0usize, 136usize];
const FN_265_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 136usize, 1usize, 102usize, 14usize];
const FN_266_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_267_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 136usize, 1usize, 102usize, 14usize];
const FN_268_CALLEES: &[usize] = &[0usize, 32usize, 123usize, 1usize, 102usize, 8usize, 128usize, 14usize];
const FN_269_CALLEES: &[usize] = &[0usize, 123usize, 102usize];
const FN_270_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize];
const FN_271_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 28usize, 0usize, 4usize, 2usize, 0usize];
const FN_272_CALLEES: &[usize] = &[0usize, 123usize, 2usize, 1usize, 0usize, 28usize, 1usize, 124usize, 126usize, 127usize, 140usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 123usize, 3usize, 0usize, 1usize, 0usize, 2usize, 28usize, 0usize, 0usize, 1usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 1usize, 139usize, 127usize, 141usize, 138usize];
const FN_275_CALLEES: &[usize] = &[0usize, 127usize, 82usize, 126usize, 13usize, 123usize, 14usize, 105usize, 102usize, 0usize];
const FN_276_CALLEES: &[usize] = &[0usize, 123usize, 82usize, 28usize, 124usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 28usize, 4usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 123usize, 126usize, 127usize, 140usize, 1usize, 1usize];
const FN_279_CALLEES: &[usize] = &[0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 22usize, 102usize, 142usize, 0usize, 11usize, 16usize, 123usize, 28usize, 9usize, 105usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 0usize, 1usize];
const FN_282_CALLEES: &[usize] = &[0usize, 100usize, 115usize, 7usize, 13usize, 17usize, 0usize, 105usize, 2usize, 4usize, 102usize];
const FN_283_CALLEES: &[usize] = &[0usize, 126usize, 127usize];
const FN_284_CALLEES: &[usize] = &[0usize, 126usize, 127usize];
const FN_285_CALLEES: &[usize] = &[0usize, 123usize];
const FN_286_CALLEES: &[usize] = &[0usize, 143usize, 123usize, 28usize, 91usize, 126usize, 127usize];
const FN_287_CALLEES: &[usize] = &[0usize, 123usize, 143usize];
const FN_288_CALLEES: &[usize] = &[0usize, 123usize, 143usize];
const FN_289_CALLEES: &[usize] = &[0usize, 136usize, 2usize, 28usize, 139usize, 123usize];
const FN_290_CALLEES: &[usize] = &[0usize, 28usize, 110usize, 1usize];
const FN_291_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 112usize, 10usize, 102usize, 1usize, 2usize, 139usize, 82usize, 118usize, 123usize];
const FN_292_CALLEES: &[usize] = &[0usize, 82usize];
const FN_293_CALLEES: &[usize] = &[0usize, 123usize, 82usize, 93usize, 107usize, 28usize, 1usize, 13usize, 14usize, 105usize, 102usize, 2usize, 126usize, 127usize, 1usize, 5usize, 111usize, 3usize, 1usize, 109usize, 0usize, 124usize, 139usize, 2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 123usize];
const FN_295_CALLEES: &[usize] = &[0usize, 123usize];
const FN_296_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 0usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 94usize, 0usize, 0usize, 16usize];
const FN_298_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 94usize, 0usize];
const FN_300_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_301_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_303_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_304_CALLEES: &[usize] = &[0usize, 127usize, 123usize, 126usize];
const FN_305_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_306_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 109usize, 0usize, 5usize, 0usize, 83usize, 94usize, 1usize, 2usize, 6usize, 92usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_307_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 1usize, 127usize, 0usize, 83usize, 94usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_308_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 123usize, 83usize, 0usize, 6usize, 0usize, 1usize, 2usize, 4usize, 0usize, 0usize, 3usize, 1usize];
const FN_309_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 5usize];
const FN_310_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_311_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_312_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 102usize, 145usize, 0usize];
const FN_313_CALLEES: &[usize] = &[0usize, 127usize, 5usize, 6usize, 123usize, 28usize, 1usize, 0usize, 0usize, 1usize, 0usize, 2usize, 3usize, 124usize, 1usize, 1usize, 0usize, 3usize, 126usize, 3usize, 4usize, 4usize];
const FN_314_CALLEES: &[usize] = &[0usize, 1usize, 123usize, 1usize, 3usize, 5usize, 0usize, 6usize, 1usize, 13usize, 16usize, 102usize, 14usize, 82usize, 0usize, 105usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 82usize, 102usize, 1usize, 0usize, 14usize, 105usize, 28usize, 2usize, 1usize, 8usize, 139usize, 7usize, 16usize];
const FN_316_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 28usize, 19usize, 20usize, 14usize, 21usize, 105usize];
const FN_317_CALLEES: &[usize] = &[0usize, 97usize, 89usize, 13usize, 28usize, 1usize, 5usize, 16usize, 1usize, 105usize];
const FN_318_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize, 82usize];
const FN_319_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_320_CALLEES: &[usize] = &[0usize, 123usize, 1usize, 12usize, 0usize, 0usize];
const FN_321_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 0usize, 0usize, 102usize, 1usize, 105usize, 0usize];
const FN_322_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize, 139usize, 82usize, 13usize, 14usize, 105usize];
const FN_323_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 1usize, 26usize, 126usize, 127usize, 138usize, 124usize];
const FN_324_CALLEES: &[usize] = &[0usize, 123usize, 13usize, 14usize, 105usize, 102usize, 19usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 1usize, 16usize, 13usize, 1usize, 28usize, 19usize, 11usize, 102usize, 14usize, 17usize, 0usize, 8usize, 128usize, 0usize, 114usize, 105usize, 1usize, 0usize];
const FN_327_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 23usize, 12usize, 13usize, 1usize, 17usize, 14usize, 0usize, 102usize, 105usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 1usize, 28usize, 19usize, 1usize, 11usize, 81usize, 102usize, 0usize, 16usize, 14usize, 0usize, 1usize, 105usize, 0usize];
const FN_329_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 19usize, 74usize, 28usize, 11usize, 85usize, 16usize, 13usize, 1usize, 1usize, 17usize, 14usize, 105usize, 13usize, 15usize, 2usize, 0usize, 10usize, 12usize, 2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 16usize, 11usize, 1usize, 102usize, 28usize, 19usize, 1usize, 17usize, 0usize, 1usize, 0usize, 10usize, 18usize, 24usize, 13usize, 14usize, 105usize, 2usize, 1usize];
const FN_331_CALLEES: &[usize] = &[0usize, 86usize, 17usize, 102usize, 1usize, 87usize, 88usize, 16usize, 0usize, 1usize, 0usize, 12usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 11usize, 14usize, 105usize, 25usize];
const FN_332_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 102usize, 11usize, 4usize, 6usize, 5usize, 2usize, 1usize, 12usize, 0usize, 0usize, 14usize];
const FN_333_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 11usize, 13usize, 1usize, 28usize, 19usize, 16usize, 102usize, 14usize, 105usize, 3usize, 2usize, 0usize, 0usize];
const FN_334_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 16usize, 11usize, 102usize, 14usize, 13usize, 1usize, 28usize, 19usize, 0usize, 105usize, 81usize, 17usize, 18usize];
const FN_335_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 28usize, 10usize, 139usize, 1usize, 18usize, 14usize, 102usize, 82usize, 105usize];
const FN_336_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 14usize, 1usize, 139usize];
const FN_337_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 139usize, 10usize, 1usize, 1usize, 105usize, 14usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 102usize, 1usize, 14usize, 105usize, 139usize, 1usize, 123usize, 82usize, 0usize];
const FN_339_CALLEES: &[usize] = &[0usize, 28usize, 10usize, 102usize, 32usize, 139usize, 1usize, 1usize, 123usize, 6usize, 14usize, 13usize, 105usize, 144usize, 5usize, 8usize, 128usize, 99usize, 18usize];
const FN_340_CALLEES: &[usize] = &[0usize, 129usize, 28usize, 136usize, 33usize, 1usize, 139usize];
const FN_341_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 136usize, 33usize, 1usize, 139usize, 10usize, 0usize];
const FN_342_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 33usize, 32usize, 0usize, 2usize, 1usize, 13usize, 102usize, 14usize, 105usize];
const FN_343_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 14usize, 1usize, 139usize];
const FN_344_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 16usize, 139usize, 1usize, 1usize, 105usize, 102usize, 14usize];
const FN_345_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 13usize, 1usize, 14usize, 105usize, 102usize, 145usize, 82usize, 3usize];
const FN_346_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 82usize, 92usize, 107usize, 28usize];
const FN_347_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 82usize, 90usize, 107usize, 28usize];
const FN_348_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 123usize, 82usize, 1usize, 102usize, 145usize, 111usize];
const FN_349_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize];
const FN_350_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 3usize, 0usize, 123usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 123usize, 1usize, 0usize, 1usize, 0usize, 0usize, 0usize, 94usize, 83usize, 2usize, 6usize, 0usize, 92usize, 1usize, 2usize];
const FN_352_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 1usize, 92usize, 10usize, 11usize, 0usize, 3usize];
const FN_353_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 28usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 3usize, 1usize, 0usize, 0usize];
const FN_354_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize];
const FN_355_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 28usize, 83usize, 1usize, 0usize, 6usize, 0usize, 0usize, 2usize, 12usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 14usize, 105usize, 1usize, 1usize, 6usize, 28usize, 0usize, 4usize, 139usize, 0usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 1usize, 102usize, 145usize, 13usize, 14usize, 105usize, 1usize, 0usize];
const FN_358_CALLEES: &[usize] = &[0usize, 0usize, 124usize, 28usize, 139usize, 1usize, 16usize, 1usize, 105usize, 96usize, 1usize, 0usize, 7usize, 0usize, 13usize, 1usize, 3usize, 123usize, 83usize, 14usize, 0usize, 6usize, 12usize];
const FN_359_CALLEES: &[usize] = &[0usize, 0usize, 124usize, 28usize, 2usize, 3usize, 123usize, 0usize, 110usize, 1usize, 0usize, 0usize, 10usize, 1usize, 1usize];
const FN_360_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 1usize, 1usize, 0usize, 3usize, 1usize, 3usize, 0usize, 0usize, 124usize, 0usize];
const FN_361_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 123usize, 0usize, 113usize, 16usize, 3usize, 6usize, 1usize, 1usize, 105usize, 83usize, 1usize, 0usize, 6usize, 7usize, 0usize, 1usize, 2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 12usize, 0usize, 3usize, 28usize, 1usize, 0usize, 124usize];
const FN_363_CALLEES: &[usize] = &[0usize, 123usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 28usize, 1usize, 0usize, 0usize, 0usize, 1usize, 7usize, 6usize, 102usize, 5usize, 2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 127usize, 1usize, 0usize, 94usize, 2usize, 123usize, 0usize];
const FN_365_CALLEES: &[usize] = &[0usize, 127usize, 1usize, 0usize, 123usize, 0usize, 117usize, 1usize];
const FN_366_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 95usize, 0usize, 1usize, 0usize, 3usize];
const FN_367_CALLEES: &[usize] = &[0usize, 28usize, 83usize, 1usize, 123usize, 2usize, 6usize, 0usize, 0usize, 12usize, 0usize, 3usize, 0usize];
const FN_368_CALLEES: &[usize] = &[0usize, 123usize, 2usize, 1usize, 1usize, 28usize, 0usize, 1usize, 0usize, 6usize, 102usize, 145usize];
const FN_369_CALLEES: &[usize] = &[0usize, 80usize];
const FN_370_CALLEES: &[usize] = &[102usize];
const FN_388_CALLEES: &[usize] = &[102usize];
const FN_398_CALLEES: &[usize] = &[102usize];
const FN_399_CALLEES: &[usize] = &[102usize];
const FN_402_CALLEES: &[usize] = &[102usize];
const FN_403_CALLEES: &[usize] = &[102usize];
const FN_405_CALLEES: &[usize] = &[102usize];
const FN_407_CALLEES: &[usize] = &[102usize];
const FN_408_CALLEES: &[usize] = &[102usize];
const FN_410_CALLEES: &[usize] = &[102usize];
const FN_415_CALLEES: &[usize] = &[102usize];
const FN_418_CALLEES: &[usize] = &[132usize];
const FN_420_CALLEES: &[usize] = &[102usize];
const FN_423_CALLEES: &[usize] = &[102usize];
const FN_424_CALLEES: &[usize] = &[136usize];
const FN_426_CALLEES: &[usize] = &[135usize];
const FN_427_CALLEES: &[usize] = &[102usize];
const FN_437_CALLEES: &[usize] = &[102usize];
const FN_438_CALLEES: &[usize] = &[102usize];
const FN_439_CALLEES: &[usize] = &[102usize];
const FN_440_CALLEES: &[usize] = &[102usize];
const FN_441_CALLEES: &[usize] = &[123usize, 144usize];
const FN_442_CALLEES: &[usize] = &[143usize];
const FN_443_CALLEES: &[usize] = &[102usize];
const FN_444_CALLEES: &[usize] = &[102usize];
const FN_445_CALLEES: &[usize] = &[102usize];
const FN_450_CALLEES: &[usize] = &[0usize, 102usize, 101usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8c0c35d66a80, step: None, globals: &[], callees: FN_365_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_4c31ffb472a1, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_3456973d7724, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_3456973d7724_step), globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_3b3c485b1ee6, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_3b3c485b1ee6_step), globals: &[], callees: FN_367_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_079a572b2a5b, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_6253177d4e90, step: None, globals: &[], callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7_step), globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_92a5ea52efc9, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eeb15bbcd44, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eeb15bbcd44_step), globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_f6f227f7fe6e, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d67e0424201a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_d67e0424201a_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_b74de1f455fd, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_b74de1f455fd_step), globals: &[], callees: FN_368_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c37387f687ba, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_348_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_343_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_266_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_37bffad2129b, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_07db18e06fe5, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_07db18e06fe5_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3c5be423beb1, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3c5be423beb1_step), globals: &[], callees: FN_345_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_331_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_238_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fe209c5586cd, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2aaeae48a362, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_922803e8dfe8, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3804ae0acb15, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b0e7b74973a2, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05e1f60998d4, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8adec88d2a0e, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30e5d26495ad, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e0bfecc4511c, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c37e22d5ea9, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5a859c017e0a, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_73cf63cf5de4, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8efe510c511d, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05837f80cfc9, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_443_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_445_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0fdec65bc44b, step: None, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2da8bf2f6b67, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_321_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_423_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4a9f3ea0864c, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac_step), globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_99cbcc266eb4, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1eeea372d6b1, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a5b67704aaef, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_66006b659e6a, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3e24d6682e9c, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d138fcd4188e, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e496e861a778, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_c92a071e62eb, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4526cf51de46, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_440_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_450_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_RET_I32,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (2229905u128, [0xa4, 0x17, 0x50, 0xc0, 0xae, 0x5e, 0x18, 0x0a, 0x1b, 0x6f, 0x55, 0x96, 0x83, 0xec, 0x05, 0xbf, 0xc1, 0xb7, 0x3b, 0x7d, 0x6c, 0x52, 0xe5, 0xd7, 0x24, 0x75, 0x98, 0x33, 0x69, 0x44, 0xbc, 0x68]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590015572",
    accounting_version: 2u32,
    wasm_sha256: [0x37, 0x23, 0xd9, 0xf5, 0xa0, 0xe5, 0x4e, 0x21, 0xf9, 0xd2, 0x6d, 0xbe, 0xf7, 0x66, 0x8b, 0x03, 0x08, 0x66, 0x1b, 0xdd, 0xe1, 0xa3, 0xfa, 0xdb, 0x74, 0x22, 0xda, 0xe9, 0x0b, 0x61, 0x05, 0xb9],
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
    let g24: i32 = 256i32;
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
    vm.heap_ptr = g24;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23];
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
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

pub mod desc_2 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[102usize];
const FN_1_CALLEES: &[usize] = &[0usize, 102usize];
const FN_2_CALLEES: &[usize] = &[0usize, 102usize];
const FN_3_CALLEES: &[usize] = &[0usize, 102usize];
const FN_4_CALLEES: &[usize] = &[0usize, 102usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 102usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 102usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 3usize, 102usize];
const FN_12_CALLEES: &[usize] = &[0usize, 116usize];
const FN_13_CALLEES: &[usize] = &[0usize, 116usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 102usize];
const FN_19_CALLEES: &[usize] = &[0usize, 102usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 102usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 116usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 102usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 102usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 102usize];
const FN_29_CALLEES: &[usize] = &[0usize, 102usize];
const FN_30_CALLEES: &[usize] = &[0usize, 102usize];
const FN_31_CALLEES: &[usize] = &[0usize, 102usize];
const FN_32_CALLEES: &[usize] = &[0usize, 102usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 117usize, 0usize, 102usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 1usize, 102usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 102usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 102usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 117usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 117usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 118usize];
const FN_40_CALLEES: &[usize] = &[0usize, 118usize];
const FN_41_CALLEES: &[usize] = &[0usize, 118usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 117usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 117usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 116usize, 102usize, 2usize, 103usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 119usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize];
const FN_57_CALLEES: &[usize] = &[0usize, 102usize];
const FN_58_CALLEES: &[usize] = &[0usize, 102usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_62_CALLEES: &[usize] = &[0usize, 102usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 117usize, 118usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 120usize, 0usize, 117usize, 118usize, 13usize, 9usize, 20usize, 104usize, 121usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 105usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 105usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 26usize, 122usize, 1usize, 123usize, 124usize, 125usize, 0usize, 19usize, 17usize, 120usize, 118usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 122usize, 102usize, 14usize, 126usize, 127usize, 124usize, 1usize, 0usize, 105usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 102usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 102usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 26usize, 16usize, 19usize, 20usize, 105usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 105usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 116usize, 14usize, 15usize, 102usize, 13usize, 14usize, 14usize, 10usize, 118usize, 15usize, 20usize, 2usize, 27usize, 105usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 26usize, 125usize, 118usize, 121usize, 2usize, 105usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 28usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 28usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 9usize, 1usize, 105usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 102usize, 28usize, 19usize, 13usize, 105usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 20usize, 21usize, 9usize, 105usize, 117usize, 104usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 102usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 1usize, 5usize, 29usize, 9usize, 105usize, 117usize, 104usize, 121usize, 125usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 26usize, 122usize, 123usize, 124usize, 125usize];
const FN_92_CALLEES: &[usize] = &[0usize, 102usize, 3usize, 128usize, 129usize, 9usize, 26usize, 17usize, 0usize, 105usize];
const FN_93_CALLEES: &[usize] = &[0usize, 102usize];
const FN_94_CALLEES: &[usize] = &[0usize, 102usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 102usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 102usize];
const FN_100_CALLEES: &[usize] = &[0usize, 102usize];
const FN_101_CALLEES: &[usize] = &[0usize, 102usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 102usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 102usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 102usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 102usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 102usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_109_CALLEES: &[usize] = &[0usize, 130usize];
const FN_110_CALLEES: &[usize] = &[0usize, 130usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[16usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 130usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 130usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 102usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 102usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 102usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 130usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 102usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 102usize];
const FN_132_CALLEES: &[usize] = &[0usize, 102usize];
const FN_133_CALLEES: &[usize] = &[0usize, 102usize];
const FN_134_CALLEES: &[usize] = &[0usize, 102usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 102usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 102usize, 0usize, 117usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 130usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 29usize, 4usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 102usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 102usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 102usize, 29usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 102usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 102usize, 0usize, 116usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 27usize, 1usize, 10usize, 1usize, 0usize, 15usize, 105usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 29usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 106usize];
const FN_172_CALLEES: &[usize] = &[0usize, 131usize];
const FN_173_CALLEES: &[usize] = &[0usize, 131usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 102usize];
const FN_179_CALLEES: &[usize] = &[0usize, 102usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 29usize, 10usize, 15usize, 0usize, 105usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 29usize, 1usize, 2usize, 10usize, 15usize, 105usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 30usize, 29usize, 27usize, 0usize, 10usize, 1usize, 0usize, 105usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 27usize, 2usize, 29usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 102usize, 29usize, 30usize, 2usize, 1usize, 10usize, 1usize, 105usize, 53usize, 1usize, 117usize, 0usize, 0usize, 133usize, 27usize, 134usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 102usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 13usize];
const FN_202_CALLEES: &[usize] = &[0usize, 28usize, 102usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 5usize, 102usize];
const FN_204_CALLEES: &[usize] = &[0usize, 102usize, 13usize, 28usize, 14usize, 1usize, 105usize, 2usize, 5usize, 135usize];
const FN_205_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 0usize, 1usize, 13usize, 16usize, 28usize, 105usize];
const FN_206_CALLEES: &[usize] = &[0usize, 12usize];
const FN_207_CALLEES: &[usize] = &[0usize, 19usize];
const FN_208_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 1usize, 28usize, 19usize];
const FN_209_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 1usize, 8usize];
const FN_210_GLOBALS: &[usize] = &[5usize];
const FN_210_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 102usize, 14usize, 2usize, 5usize, 16usize, 105usize];
const FN_211_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 14usize, 14usize, 2usize, 5usize, 16usize, 105usize];
const FN_212_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 5usize, 14usize, 8usize, 102usize, 105usize];
const FN_213_CALLEES: &[usize] = &[0usize, 28usize, 1usize, 13usize, 16usize, 105usize];
const FN_214_CALLEES: &[usize] = &[0usize, 76usize, 13usize, 2usize, 1usize, 14usize, 105usize, 1usize, 5usize, 137usize, 102usize];
const FN_215_CALLEES: &[usize] = &[0usize, 104usize];
const FN_216_CALLEES: &[usize] = &[0usize];
const FN_217_GLOBALS: &[usize] = &[5usize];
const FN_217_CALLEES: &[usize] = &[0usize, 23usize, 107usize, 24usize, 102usize, 74usize];
const FN_218_CALLEES: &[usize] = &[0usize, 107usize];
const FN_219_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 28usize, 19usize, 1usize, 73usize, 0usize, 0usize, 2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 24usize, 98usize, 23usize];
const FN_221_CALLEES: &[usize] = &[0usize, 2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_225_CALLEES: &[usize] = &[0usize, 102usize];
const FN_226_CALLEES: &[usize] = &[0usize, 102usize];
const FN_227_CALLEES: &[usize] = &[0usize, 102usize];
const FN_228_CALLEES: &[usize] = &[0usize, 0usize, 102usize, 1usize, 0usize];
const FN_229_CALLEES: &[usize] = &[0usize, 102usize, 1usize];
const FN_230_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_231_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize];
const FN_233_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_234_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_235_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_236_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_237_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_239_CALLEES: &[usize] = &[0usize, 102usize, 9usize, 11usize, 138usize, 13usize, 2usize, 31usize, 105usize];
const FN_240_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 102usize, 8usize, 128usize];
const FN_241_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 28usize, 11usize, 0usize, 1usize, 105usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 28usize, 39usize, 16usize, 1usize];
const FN_243_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize];
const FN_244_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 102usize];
const FN_245_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 0usize, 102usize, 1usize, 2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 102usize];
const FN_247_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 11usize, 0usize, 102usize, 2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 102usize];
const FN_249_CALLEES: &[usize] = &[0usize, 0usize, 28usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 105usize, 102usize];
const FN_250_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 20usize, 19usize];
const FN_251_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 2usize, 16usize];
const FN_252_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 1usize, 20usize, 21usize, 81usize, 102usize, 19usize, 0usize, 1usize, 13usize, 2usize, 13usize, 14usize, 105usize, 12usize];
const FN_253_CALLEES: &[usize] = &[0usize, 102usize, 139usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize];
const FN_256_CALLEES: &[usize] = &[0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 1usize, 0usize];
const FN_258_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 10usize, 16usize, 11usize, 13usize, 1usize, 28usize, 19usize, 1usize, 102usize, 14usize, 0usize, 17usize, 114usize, 105usize, 2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 5usize, 6usize, 16usize, 13usize, 15usize, 2usize, 0usize, 12usize, 11usize, 10usize, 4usize, 5usize];
const FN_260_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 1usize, 14usize, 84usize, 0usize, 13usize, 12usize, 11usize, 14usize, 105usize];
const FN_262_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 105usize, 102usize];
const FN_263_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 105usize];
const FN_264_CALLEES: &[usize] = &[0usize, 136usize];
const FN_265_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 136usize, 1usize, 102usize, 14usize];
const FN_266_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_267_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 136usize, 1usize, 102usize, 14usize];
const FN_268_CALLEES: &[usize] = &[0usize, 32usize, 123usize, 1usize, 102usize, 8usize, 128usize, 14usize];
const FN_269_CALLEES: &[usize] = &[0usize, 123usize, 102usize];
const FN_270_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize];
const FN_271_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 28usize, 0usize, 4usize, 2usize, 0usize];
const FN_272_CALLEES: &[usize] = &[0usize, 123usize, 2usize, 1usize, 0usize, 28usize, 1usize, 124usize, 126usize, 127usize, 140usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 123usize, 3usize, 0usize, 1usize, 0usize, 2usize, 28usize, 0usize, 0usize, 1usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 1usize, 139usize, 127usize, 141usize, 138usize];
const FN_275_CALLEES: &[usize] = &[0usize, 127usize, 82usize, 126usize, 13usize, 123usize, 14usize, 105usize, 102usize, 0usize];
const FN_276_CALLEES: &[usize] = &[0usize, 123usize, 82usize, 28usize, 124usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 28usize, 4usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 123usize, 126usize, 127usize, 140usize, 1usize, 1usize];
const FN_279_CALLEES: &[usize] = &[0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 22usize, 102usize, 142usize, 0usize, 11usize, 16usize, 123usize, 28usize, 9usize, 105usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 0usize, 1usize];
const FN_282_CALLEES: &[usize] = &[0usize, 100usize, 115usize, 7usize, 13usize, 17usize, 0usize, 105usize, 2usize, 4usize, 102usize];
const FN_283_CALLEES: &[usize] = &[0usize, 126usize, 127usize];
const FN_284_CALLEES: &[usize] = &[0usize, 126usize, 127usize];
const FN_285_CALLEES: &[usize] = &[0usize, 123usize];
const FN_286_CALLEES: &[usize] = &[0usize, 143usize, 123usize, 28usize, 91usize, 126usize, 127usize];
const FN_287_CALLEES: &[usize] = &[0usize, 123usize, 143usize];
const FN_288_CALLEES: &[usize] = &[0usize, 123usize, 143usize];
const FN_289_CALLEES: &[usize] = &[0usize, 136usize, 2usize, 28usize, 139usize, 123usize];
const FN_290_CALLEES: &[usize] = &[0usize, 28usize, 110usize, 1usize];
const FN_291_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 112usize, 10usize, 102usize, 1usize, 2usize, 139usize, 82usize, 118usize, 123usize];
const FN_292_CALLEES: &[usize] = &[0usize, 82usize];
const FN_293_CALLEES: &[usize] = &[0usize, 123usize, 82usize, 93usize, 107usize, 28usize, 1usize, 13usize, 14usize, 105usize, 102usize, 2usize, 126usize, 127usize, 1usize, 5usize, 111usize, 3usize, 1usize, 109usize, 0usize, 124usize, 139usize, 2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 123usize];
const FN_295_CALLEES: &[usize] = &[0usize, 123usize];
const FN_296_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 0usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 94usize, 0usize, 0usize, 16usize];
const FN_298_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 94usize, 0usize];
const FN_300_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_301_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_303_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_304_CALLEES: &[usize] = &[0usize, 127usize, 123usize, 126usize];
const FN_305_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_306_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 109usize, 0usize, 5usize, 0usize, 83usize, 94usize, 1usize, 2usize, 6usize, 92usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_307_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 1usize, 127usize, 0usize, 83usize, 94usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_308_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 123usize, 83usize, 0usize, 6usize, 0usize, 1usize, 2usize, 4usize, 0usize, 0usize, 3usize, 1usize];
const FN_309_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 5usize];
const FN_310_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_311_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_312_CALLEES: &[usize] = &[0usize, 1usize, 143usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 102usize, 145usize, 0usize];
const FN_313_CALLEES: &[usize] = &[0usize, 127usize, 5usize, 6usize, 123usize, 28usize, 1usize, 0usize, 0usize, 1usize, 0usize, 2usize, 3usize, 124usize, 1usize, 1usize, 0usize, 3usize, 126usize, 3usize, 4usize, 4usize];
const FN_314_CALLEES: &[usize] = &[0usize, 1usize, 123usize, 1usize, 3usize, 5usize, 0usize, 6usize, 1usize, 13usize, 16usize, 102usize, 14usize, 82usize, 0usize, 105usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 82usize, 102usize, 1usize, 0usize, 14usize, 105usize, 28usize, 2usize, 1usize, 8usize, 139usize, 7usize, 16usize];
const FN_316_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 28usize, 19usize, 20usize, 14usize, 21usize, 105usize];
const FN_317_CALLEES: &[usize] = &[0usize, 97usize, 89usize, 13usize, 28usize, 1usize, 5usize, 16usize, 1usize, 105usize];
const FN_318_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize, 82usize];
const FN_319_CALLEES: &[usize] = &[0usize, 28usize, 139usize, 1usize];
const FN_320_CALLEES: &[usize] = &[0usize, 123usize, 1usize, 12usize, 0usize, 0usize];
const FN_321_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 0usize, 0usize, 102usize, 1usize, 105usize, 0usize];
const FN_322_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 102usize, 139usize, 82usize, 13usize, 14usize, 105usize];
const FN_323_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 1usize, 26usize, 126usize, 127usize, 138usize, 124usize];
const FN_324_CALLEES: &[usize] = &[0usize, 123usize, 13usize, 14usize, 105usize, 102usize, 19usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 1usize, 16usize, 13usize, 1usize, 28usize, 19usize, 11usize, 102usize, 14usize, 17usize, 0usize, 8usize, 128usize, 0usize, 114usize, 105usize, 1usize, 0usize];
const FN_327_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 23usize, 12usize, 13usize, 1usize, 17usize, 14usize, 0usize, 102usize, 105usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 1usize, 28usize, 19usize, 1usize, 11usize, 81usize, 102usize, 0usize, 16usize, 14usize, 0usize, 1usize, 105usize, 0usize];
const FN_329_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 19usize, 74usize, 28usize, 11usize, 85usize, 16usize, 13usize, 1usize, 1usize, 17usize, 14usize, 105usize, 13usize, 15usize, 2usize, 0usize, 10usize, 12usize, 2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 16usize, 11usize, 1usize, 102usize, 28usize, 19usize, 1usize, 17usize, 0usize, 1usize, 0usize, 10usize, 18usize, 24usize, 13usize, 14usize, 105usize, 2usize, 1usize];
const FN_331_CALLEES: &[usize] = &[0usize, 86usize, 17usize, 102usize, 1usize, 87usize, 88usize, 16usize, 0usize, 1usize, 0usize, 12usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 11usize, 14usize, 105usize, 25usize];
const FN_332_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 102usize, 11usize, 4usize, 6usize, 5usize, 2usize, 1usize, 12usize, 0usize, 0usize, 14usize];
const FN_333_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 11usize, 13usize, 1usize, 28usize, 19usize, 16usize, 102usize, 14usize, 105usize, 3usize, 2usize, 0usize, 0usize];
const FN_334_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 16usize, 11usize, 102usize, 14usize, 13usize, 1usize, 28usize, 19usize, 0usize, 105usize, 81usize, 17usize, 18usize];
const FN_335_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 28usize, 10usize, 139usize, 1usize, 18usize, 14usize, 102usize, 82usize, 105usize];
const FN_336_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 14usize, 1usize, 139usize];
const FN_337_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 139usize, 10usize, 1usize, 1usize, 105usize, 14usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 102usize, 1usize, 14usize, 105usize, 139usize, 1usize, 123usize, 82usize, 0usize];
const FN_339_CALLEES: &[usize] = &[0usize, 28usize, 10usize, 102usize, 32usize, 139usize, 1usize, 1usize, 123usize, 6usize, 14usize, 13usize, 105usize, 144usize, 5usize, 8usize, 128usize, 99usize, 18usize];
const FN_340_CALLEES: &[usize] = &[0usize, 129usize, 28usize, 136usize, 33usize, 1usize, 139usize];
const FN_341_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 136usize, 33usize, 1usize, 139usize, 10usize, 0usize];
const FN_342_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 33usize, 32usize, 0usize, 2usize, 1usize, 13usize, 102usize, 14usize, 105usize];
const FN_343_CALLEES: &[usize] = &[0usize, 28usize, 136usize, 10usize, 102usize, 14usize, 1usize, 139usize];
const FN_344_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 16usize, 139usize, 1usize, 1usize, 105usize, 102usize, 14usize];
const FN_345_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 13usize, 1usize, 14usize, 105usize, 102usize, 145usize, 82usize, 3usize];
const FN_346_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 82usize, 92usize, 107usize, 28usize];
const FN_347_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 82usize, 90usize, 107usize, 28usize];
const FN_348_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 123usize, 82usize, 1usize, 102usize, 145usize, 111usize];
const FN_349_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize];
const FN_350_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 3usize, 0usize, 123usize];
const FN_351_CALLEES: &[usize] = &[0usize, 117usize, 123usize, 1usize, 0usize, 1usize, 0usize, 0usize, 0usize, 94usize, 83usize, 2usize, 6usize, 0usize, 92usize, 1usize, 2usize];
const FN_352_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 1usize, 92usize, 10usize, 11usize, 0usize, 3usize];
const FN_353_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 28usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 3usize, 1usize, 0usize, 0usize];
const FN_354_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize];
const FN_355_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 28usize, 83usize, 1usize, 0usize, 6usize, 0usize, 0usize, 2usize, 12usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 14usize, 105usize, 1usize, 1usize, 6usize, 28usize, 0usize, 4usize, 139usize, 0usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 1usize, 102usize, 145usize, 13usize, 14usize, 105usize, 1usize, 0usize];
const FN_358_CALLEES: &[usize] = &[0usize, 0usize, 124usize, 28usize, 139usize, 1usize, 16usize, 1usize, 105usize, 96usize, 1usize, 0usize, 7usize, 0usize, 13usize, 1usize, 3usize, 123usize, 83usize, 14usize, 0usize, 6usize, 12usize];
const FN_359_CALLEES: &[usize] = &[0usize, 0usize, 124usize, 28usize, 2usize, 3usize, 123usize, 0usize, 110usize, 1usize, 0usize, 0usize, 10usize, 1usize, 1usize];
const FN_360_CALLEES: &[usize] = &[0usize, 123usize, 28usize, 1usize, 1usize, 0usize, 3usize, 1usize, 3usize, 0usize, 0usize, 124usize, 0usize];
const FN_361_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 123usize, 0usize, 113usize, 16usize, 3usize, 6usize, 1usize, 1usize, 105usize, 83usize, 1usize, 0usize, 6usize, 7usize, 0usize, 1usize, 2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 3usize, 123usize, 0usize, 83usize, 1usize, 0usize, 6usize, 12usize, 0usize, 3usize, 28usize, 1usize, 0usize, 124usize];
const FN_363_CALLEES: &[usize] = &[0usize, 123usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 28usize, 1usize, 0usize, 0usize, 0usize, 1usize, 7usize, 6usize, 102usize, 5usize, 2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 127usize, 1usize, 0usize, 94usize, 2usize, 123usize, 0usize];
const FN_365_CALLEES: &[usize] = &[0usize, 127usize, 1usize, 0usize, 123usize, 0usize, 117usize, 1usize];
const FN_366_CALLEES: &[usize] = &[0usize, 123usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 95usize, 0usize, 1usize, 0usize, 3usize];
const FN_367_CALLEES: &[usize] = &[0usize, 28usize, 83usize, 1usize, 123usize, 2usize, 6usize, 0usize, 0usize, 12usize, 0usize, 3usize, 0usize];
const FN_368_CALLEES: &[usize] = &[0usize, 123usize, 2usize, 1usize, 1usize, 28usize, 0usize, 1usize, 0usize, 6usize, 102usize, 145usize];
const FN_369_CALLEES: &[usize] = &[0usize, 80usize];
const FN_370_CALLEES: &[usize] = &[102usize];
const FN_388_CALLEES: &[usize] = &[102usize];
const FN_398_CALLEES: &[usize] = &[102usize];
const FN_399_CALLEES: &[usize] = &[102usize];
const FN_402_CALLEES: &[usize] = &[102usize];
const FN_403_CALLEES: &[usize] = &[102usize];
const FN_405_CALLEES: &[usize] = &[102usize];
const FN_407_CALLEES: &[usize] = &[102usize];
const FN_408_CALLEES: &[usize] = &[102usize];
const FN_410_CALLEES: &[usize] = &[102usize];
const FN_415_CALLEES: &[usize] = &[102usize];
const FN_418_CALLEES: &[usize] = &[132usize];
const FN_420_CALLEES: &[usize] = &[102usize];
const FN_423_CALLEES: &[usize] = &[102usize];
const FN_424_CALLEES: &[usize] = &[136usize];
const FN_426_CALLEES: &[usize] = &[135usize];
const FN_427_CALLEES: &[usize] = &[102usize];
const FN_437_CALLEES: &[usize] = &[102usize];
const FN_438_CALLEES: &[usize] = &[102usize];
const FN_439_CALLEES: &[usize] = &[102usize];
const FN_440_CALLEES: &[usize] = &[102usize];
const FN_441_CALLEES: &[usize] = &[123usize, 144usize];
const FN_442_CALLEES: &[usize] = &[143usize];
const FN_443_CALLEES: &[usize] = &[102usize];
const FN_444_CALLEES: &[usize] = &[102usize];
const FN_445_CALLEES: &[usize] = &[102usize];
const FN_450_CALLEES: &[usize] = &[0usize, 102usize, 101usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8c0c35d66a80, step: None, globals: &[], callees: FN_365_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_4c31ffb472a1, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_3456973d7724, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_3456973d7724_step), globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_3b3c485b1ee6, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_3b3c485b1ee6_step), globals: &[], callees: FN_367_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_079a572b2a5b, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_6253177d4e90, step: None, globals: &[], callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7_step), globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_92a5ea52efc9, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eeb15bbcd44, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eeb15bbcd44_step), globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_f6f227f7fe6e, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d67e0424201a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_d67e0424201a_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_b74de1f455fd, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_b74de1f455fd_step), globals: &[], callees: FN_368_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c37387f687ba, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_348_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_343_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_266_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_37bffad2129b, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_07db18e06fe5, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_07db18e06fe5_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3c5be423beb1, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3c5be423beb1_step), globals: &[], callees: FN_345_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_331_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_238_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fe209c5586cd, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2aaeae48a362, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_922803e8dfe8, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3804ae0acb15, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b0e7b74973a2, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05e1f60998d4, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8adec88d2a0e, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30e5d26495ad, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e0bfecc4511c, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c37e22d5ea9, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5a859c017e0a, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_73cf63cf5de4, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8efe510c511d, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_443_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_445_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0fdec65bc44b, step: None, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2da8bf2f6b67, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_321_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_423_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4a9f3ea0864c, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac_step), globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_99cbcc266eb4, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1eeea372d6b1, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a5b67704aaef, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_66006b659e6a, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3e24d6682e9c, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d138fcd4188e, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e496e861a778, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4526cf51de46, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_440_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_450_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_RET_I32,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (2229905u128, [0xfb, 0x22, 0xca, 0x21, 0xb4, 0x9a, 0x2f, 0xb3, 0x99, 0xeb, 0x2a, 0xe8, 0x6d, 0x7a, 0xbc, 0xc5, 0xfa, 0x7f, 0xb2, 0x16, 0x80, 0x2e, 0xbe, 0x67, 0x0e, 0x00, 0xf1, 0xef, 0x08, 0x5b, 0xa2, 0xe5]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590017410",
    accounting_version: 2u32,
    wasm_sha256: [0xff, 0x96, 0x8c, 0xc5, 0xb7, 0xbd, 0x0e, 0x1b, 0x92, 0x8d, 0xe9, 0x98, 0x62, 0x23, 0xee, 0xb9, 0xeb, 0x3d, 0xe1, 0xc3, 0x07, 0x4a, 0x3a, 0xa4, 0x12, 0x80, 0xa6, 0x20, 0x74, 0x2f, 0xf0, 0x1c],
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
    let g24: i32 = 256i32;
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
    vm.heap_ptr = g24;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23];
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
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

pub mod desc_3 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[102usize];
const FN_1_CALLEES: &[usize] = &[0usize, 102usize];
const FN_2_CALLEES: &[usize] = &[0usize, 102usize];
const FN_3_CALLEES: &[usize] = &[0usize, 102usize];
const FN_4_CALLEES: &[usize] = &[0usize, 102usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 102usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 102usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 3usize, 102usize];
const FN_12_CALLEES: &[usize] = &[0usize, 115usize];
const FN_13_CALLEES: &[usize] = &[0usize, 115usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 102usize];
const FN_19_CALLEES: &[usize] = &[0usize, 102usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 102usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 115usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 102usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 102usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 102usize];
const FN_29_CALLEES: &[usize] = &[0usize, 102usize];
const FN_30_CALLEES: &[usize] = &[0usize, 102usize];
const FN_31_CALLEES: &[usize] = &[0usize, 102usize];
const FN_32_CALLEES: &[usize] = &[0usize, 102usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 116usize, 0usize, 102usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 116usize, 1usize, 102usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 102usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 102usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 116usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 116usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 117usize];
const FN_40_CALLEES: &[usize] = &[0usize, 117usize];
const FN_41_CALLEES: &[usize] = &[0usize, 117usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 116usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 116usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 115usize, 102usize, 2usize, 103usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 118usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize];
const FN_57_CALLEES: &[usize] = &[0usize, 102usize];
const FN_58_CALLEES: &[usize] = &[0usize, 102usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_62_CALLEES: &[usize] = &[0usize, 102usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 116usize, 117usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 119usize, 0usize, 116usize, 117usize, 13usize, 9usize, 20usize, 104usize, 120usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 105usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 105usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 26usize, 121usize, 1usize, 122usize, 123usize, 124usize, 0usize, 19usize, 17usize, 119usize, 117usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 121usize, 102usize, 14usize, 125usize, 126usize, 123usize, 1usize, 0usize, 105usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 102usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 102usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 26usize, 16usize, 19usize, 20usize, 105usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 105usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 115usize, 14usize, 15usize, 102usize, 13usize, 14usize, 14usize, 10usize, 117usize, 15usize, 20usize, 2usize, 27usize, 105usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 26usize, 124usize, 117usize, 120usize, 2usize, 105usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 28usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 28usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 9usize, 1usize, 105usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 102usize, 28usize, 19usize, 13usize, 105usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 20usize, 21usize, 9usize, 105usize, 116usize, 104usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 102usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 1usize, 5usize, 29usize, 9usize, 105usize, 116usize, 104usize, 120usize, 124usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 26usize, 121usize, 122usize, 123usize, 124usize];
const FN_92_CALLEES: &[usize] = &[0usize, 102usize, 3usize, 127usize, 128usize, 9usize, 26usize, 17usize, 0usize, 105usize];
const FN_93_CALLEES: &[usize] = &[0usize, 102usize];
const FN_94_CALLEES: &[usize] = &[0usize, 102usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 102usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 102usize];
const FN_100_CALLEES: &[usize] = &[0usize, 102usize];
const FN_101_CALLEES: &[usize] = &[0usize, 102usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 102usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 102usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 102usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 102usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 102usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_109_CALLEES: &[usize] = &[0usize, 129usize];
const FN_110_CALLEES: &[usize] = &[0usize, 129usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[16usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[19usize, 16usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 129usize, 102usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 129usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 129usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 102usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 102usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 102usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 129usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 129usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 102usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 102usize];
const FN_132_CALLEES: &[usize] = &[0usize, 102usize];
const FN_133_CALLEES: &[usize] = &[0usize, 102usize];
const FN_134_CALLEES: &[usize] = &[0usize, 102usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 102usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 102usize, 0usize, 116usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 129usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 29usize, 4usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 102usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 102usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 102usize, 29usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 102usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 102usize, 0usize, 115usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 27usize, 1usize, 10usize, 1usize, 0usize, 15usize, 105usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 29usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 106usize];
const FN_172_CALLEES: &[usize] = &[0usize, 130usize];
const FN_173_CALLEES: &[usize] = &[0usize, 130usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 102usize];
const FN_179_CALLEES: &[usize] = &[0usize, 102usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 29usize, 10usize, 15usize, 0usize, 105usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 29usize, 1usize, 2usize, 10usize, 15usize, 105usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 30usize, 29usize, 27usize, 0usize, 10usize, 1usize, 0usize, 105usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 27usize, 2usize, 29usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 102usize, 29usize, 30usize, 2usize, 1usize, 10usize, 1usize, 105usize, 53usize, 1usize, 116usize, 0usize, 0usize, 132usize, 27usize, 133usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 102usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 13usize];
const FN_202_CALLEES: &[usize] = &[0usize, 28usize, 102usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 5usize, 102usize];
const FN_204_CALLEES: &[usize] = &[0usize, 102usize, 13usize, 28usize, 14usize, 1usize, 105usize, 2usize, 5usize, 134usize];
const FN_205_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 0usize, 1usize, 13usize, 16usize, 28usize, 105usize];
const FN_206_CALLEES: &[usize] = &[0usize, 12usize];
const FN_207_CALLEES: &[usize] = &[0usize, 19usize];
const FN_208_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 1usize, 28usize, 19usize];
const FN_209_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 1usize, 8usize];
const FN_210_GLOBALS: &[usize] = &[5usize];
const FN_210_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 102usize, 14usize, 2usize, 5usize, 16usize, 105usize];
const FN_211_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 14usize, 14usize, 2usize, 5usize, 16usize, 105usize];
const FN_212_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 5usize, 14usize, 8usize, 102usize, 105usize];
const FN_213_CALLEES: &[usize] = &[0usize, 28usize, 1usize, 13usize, 16usize, 105usize];
const FN_214_CALLEES: &[usize] = &[0usize, 76usize, 13usize, 2usize, 1usize, 14usize, 105usize, 1usize, 5usize, 136usize, 102usize];
const FN_215_CALLEES: &[usize] = &[0usize, 104usize];
const FN_216_CALLEES: &[usize] = &[0usize];
const FN_217_GLOBALS: &[usize] = &[5usize];
const FN_217_CALLEES: &[usize] = &[0usize, 23usize, 107usize, 24usize, 102usize, 74usize];
const FN_218_CALLEES: &[usize] = &[0usize, 107usize];
const FN_219_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 28usize, 19usize, 1usize, 73usize, 0usize, 0usize, 2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 24usize, 98usize, 23usize];
const FN_221_CALLEES: &[usize] = &[0usize, 2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_225_CALLEES: &[usize] = &[0usize, 102usize];
const FN_226_CALLEES: &[usize] = &[0usize, 102usize];
const FN_227_CALLEES: &[usize] = &[0usize, 102usize];
const FN_228_CALLEES: &[usize] = &[0usize, 0usize, 102usize, 1usize, 0usize];
const FN_229_CALLEES: &[usize] = &[0usize, 102usize, 1usize];
const FN_230_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_231_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize];
const FN_233_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_234_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_235_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_236_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_237_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_239_CALLEES: &[usize] = &[0usize, 102usize, 9usize, 11usize, 137usize, 13usize, 2usize, 31usize, 105usize];
const FN_240_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 102usize, 8usize, 127usize];
const FN_241_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 28usize, 11usize, 0usize, 1usize, 105usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 28usize, 39usize, 16usize, 1usize];
const FN_243_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize];
const FN_244_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 102usize];
const FN_245_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 0usize, 102usize, 1usize, 2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 102usize];
const FN_247_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 11usize, 0usize, 102usize, 2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 102usize];
const FN_249_CALLEES: &[usize] = &[0usize, 0usize, 28usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 105usize, 102usize];
const FN_250_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 20usize, 19usize];
const FN_251_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 2usize, 16usize];
const FN_252_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 1usize, 20usize, 21usize, 81usize, 102usize, 19usize, 0usize, 1usize, 13usize, 2usize, 13usize, 14usize, 105usize, 12usize];
const FN_253_CALLEES: &[usize] = &[0usize, 102usize, 138usize];
const FN_254_CALLEES: &[usize] = &[0usize];
const FN_255_CALLEES: &[usize] = &[0usize];
const FN_256_CALLEES: &[usize] = &[0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 1usize, 0usize];
const FN_258_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 10usize, 16usize, 11usize, 13usize, 1usize, 28usize, 19usize, 1usize, 102usize, 14usize, 0usize, 17usize, 113usize, 105usize, 2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 5usize, 6usize, 16usize, 13usize, 15usize, 2usize, 0usize, 12usize, 11usize, 10usize, 4usize, 5usize];
const FN_260_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 1usize, 14usize, 84usize, 0usize, 13usize, 12usize, 11usize, 14usize, 105usize];
const FN_262_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 105usize, 102usize];
const FN_263_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 105usize];
const FN_264_CALLEES: &[usize] = &[0usize, 135usize];
const FN_265_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 135usize, 1usize, 102usize, 14usize];
const FN_266_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_267_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 135usize, 1usize, 102usize, 14usize];
const FN_268_CALLEES: &[usize] = &[0usize, 32usize, 122usize, 1usize, 102usize, 8usize, 127usize, 14usize];
const FN_269_CALLEES: &[usize] = &[0usize, 122usize, 102usize];
const FN_270_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 102usize];
const FN_271_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 28usize, 0usize, 4usize, 2usize, 0usize];
const FN_272_CALLEES: &[usize] = &[0usize, 122usize, 2usize, 1usize, 0usize, 28usize, 1usize, 123usize, 125usize, 126usize, 139usize, 0usize];
const FN_273_CALLEES: &[usize] = &[0usize, 122usize, 3usize, 0usize, 1usize, 0usize, 2usize, 28usize, 0usize, 0usize, 1usize, 0usize];
const FN_274_CALLEES: &[usize] = &[0usize, 28usize, 135usize, 10usize, 102usize, 1usize, 138usize, 126usize, 140usize, 137usize];
const FN_275_CALLEES: &[usize] = &[0usize, 126usize, 82usize, 125usize, 13usize, 122usize, 14usize, 105usize, 102usize, 0usize];
const FN_276_CALLEES: &[usize] = &[0usize, 122usize, 82usize, 28usize, 123usize, 1usize];
const FN_277_CALLEES: &[usize] = &[0usize, 28usize, 4usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 122usize, 125usize, 126usize, 139usize, 1usize, 1usize];
const FN_279_CALLEES: &[usize] = &[0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 22usize, 102usize, 141usize, 0usize, 11usize, 16usize, 122usize, 28usize, 9usize, 105usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 0usize, 1usize];
const FN_282_CALLEES: &[usize] = &[0usize, 100usize, 114usize, 8usize, 13usize, 17usize, 0usize, 105usize, 2usize, 4usize, 102usize];
const FN_283_CALLEES: &[usize] = &[0usize, 125usize, 126usize];
const FN_284_CALLEES: &[usize] = &[0usize, 125usize, 126usize];
const FN_285_CALLEES: &[usize] = &[0usize, 122usize];
const FN_286_CALLEES: &[usize] = &[0usize, 142usize, 122usize, 28usize, 91usize, 125usize, 126usize];
const FN_287_CALLEES: &[usize] = &[0usize, 122usize, 142usize];
const FN_288_CALLEES: &[usize] = &[0usize, 122usize, 142usize];
const FN_289_CALLEES: &[usize] = &[0usize, 135usize, 2usize, 28usize, 138usize, 122usize];
const FN_290_CALLEES: &[usize] = &[0usize, 2usize, 28usize, 123usize, 110usize, 1usize];
const FN_291_CALLEES: &[usize] = &[0usize, 28usize, 135usize, 6usize, 10usize, 102usize, 1usize, 2usize, 138usize, 82usize, 117usize, 122usize];
const FN_292_CALLEES: &[usize] = &[0usize, 82usize];
const FN_293_CALLEES: &[usize] = &[0usize, 122usize, 82usize, 93usize, 107usize, 28usize, 1usize, 13usize, 14usize, 105usize, 102usize, 2usize, 125usize, 126usize, 1usize, 5usize, 111usize, 3usize, 1usize, 109usize, 0usize, 123usize, 138usize, 2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 122usize];
const FN_295_CALLEES: &[usize] = &[0usize, 122usize];
const FN_296_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 0usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 94usize, 0usize, 0usize, 16usize];
const FN_298_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_299_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 94usize, 0usize];
const FN_300_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_301_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_303_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_304_CALLEES: &[usize] = &[0usize, 126usize, 122usize, 125usize];
const FN_305_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_306_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 109usize, 0usize, 5usize, 0usize, 83usize, 94usize, 1usize, 2usize, 6usize, 92usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_307_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 0usize, 1usize, 126usize, 0usize, 83usize, 94usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_308_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 122usize, 83usize, 0usize, 6usize, 0usize, 1usize, 2usize, 4usize, 0usize, 0usize, 3usize, 1usize];
const FN_309_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 5usize];
const FN_310_CALLEES: &[usize] = &[0usize, 28usize, 138usize, 1usize];
const FN_311_CALLEES: &[usize] = &[0usize, 28usize, 138usize, 1usize];
const FN_312_CALLEES: &[usize] = &[0usize, 1usize, 142usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 102usize, 144usize, 0usize];
const FN_313_CALLEES: &[usize] = &[0usize, 126usize, 5usize, 6usize, 122usize, 28usize, 1usize, 0usize, 0usize, 1usize, 0usize, 2usize, 3usize, 123usize, 1usize, 1usize, 0usize, 3usize, 125usize, 3usize, 4usize, 4usize];
const FN_314_CALLEES: &[usize] = &[0usize, 1usize, 122usize, 1usize, 3usize, 5usize, 0usize, 6usize, 1usize, 13usize, 16usize, 102usize, 14usize, 82usize, 2usize, 28usize, 123usize, 0usize, 105usize];
const FN_315_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 82usize, 102usize, 1usize, 0usize, 14usize, 105usize, 28usize, 2usize, 1usize, 8usize, 138usize, 7usize, 16usize];
const FN_316_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 28usize, 19usize, 20usize, 14usize, 21usize, 105usize];
const FN_317_CALLEES: &[usize] = &[0usize, 97usize, 89usize, 13usize, 28usize, 1usize, 5usize, 16usize, 1usize, 105usize];
const FN_318_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 102usize, 82usize];
const FN_319_CALLEES: &[usize] = &[0usize, 28usize, 138usize, 1usize];
const FN_320_CALLEES: &[usize] = &[0usize, 122usize, 1usize, 12usize, 0usize, 0usize];
const FN_321_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 0usize, 0usize, 102usize, 1usize, 105usize, 0usize];
const FN_322_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 102usize, 138usize, 82usize, 13usize, 14usize, 105usize];
const FN_323_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 1usize, 26usize, 125usize, 126usize, 137usize, 123usize];
const FN_324_CALLEES: &[usize] = &[0usize, 122usize, 13usize, 14usize, 105usize, 102usize, 19usize, 0usize];
const FN_325_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 1usize, 16usize, 13usize, 1usize, 28usize, 19usize, 11usize, 102usize, 14usize, 0usize, 17usize, 8usize, 127usize, 0usize, 113usize, 105usize, 1usize, 0usize];
const FN_327_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 23usize, 12usize, 13usize, 1usize, 17usize, 14usize, 0usize, 102usize, 105usize, 0usize];
const FN_328_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 1usize, 28usize, 19usize, 1usize, 11usize, 81usize, 102usize, 0usize, 16usize, 14usize, 0usize, 1usize, 105usize, 0usize];
const FN_329_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 19usize, 74usize, 28usize, 11usize, 85usize, 16usize, 13usize, 1usize, 1usize, 17usize, 14usize, 105usize, 13usize, 15usize, 2usize, 0usize, 10usize, 12usize, 2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 16usize, 11usize, 1usize, 102usize, 28usize, 19usize, 1usize, 17usize, 0usize, 1usize, 0usize, 10usize, 18usize, 24usize, 13usize, 14usize, 105usize, 2usize, 1usize];
const FN_331_CALLEES: &[usize] = &[0usize, 86usize, 17usize, 102usize, 1usize, 87usize, 88usize, 16usize, 0usize, 1usize, 0usize, 12usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 11usize, 14usize, 105usize, 25usize];
const FN_332_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 102usize, 11usize, 4usize, 6usize, 5usize, 2usize, 1usize, 12usize, 0usize, 0usize, 14usize];
const FN_333_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 11usize, 13usize, 1usize, 28usize, 19usize, 16usize, 102usize, 14usize, 105usize, 3usize, 2usize, 0usize, 0usize];
const FN_334_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 10usize, 16usize, 11usize, 102usize, 14usize, 13usize, 1usize, 28usize, 19usize, 0usize, 105usize, 81usize, 17usize, 18usize];
const FN_335_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 28usize, 10usize, 138usize, 1usize, 18usize, 14usize, 102usize, 82usize, 105usize];
const FN_336_CALLEES: &[usize] = &[0usize, 28usize, 135usize, 10usize, 102usize, 14usize, 1usize, 138usize];
const FN_337_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 138usize, 10usize, 1usize, 1usize, 105usize, 14usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 102usize, 1usize, 14usize, 105usize, 138usize, 1usize, 122usize, 82usize, 0usize];
const FN_339_CALLEES: &[usize] = &[0usize, 28usize, 10usize, 102usize, 32usize, 138usize, 1usize, 1usize, 122usize, 7usize, 14usize, 13usize, 105usize, 2usize, 123usize, 143usize, 5usize, 8usize, 127usize, 99usize, 18usize];
const FN_340_CALLEES: &[usize] = &[0usize, 128usize, 28usize, 135usize, 33usize, 1usize, 138usize];
const FN_341_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 135usize, 33usize, 1usize, 138usize, 10usize, 0usize];
const FN_342_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 33usize, 32usize, 0usize, 2usize, 1usize, 13usize, 102usize, 14usize, 105usize];
const FN_343_CALLEES: &[usize] = &[0usize, 28usize, 135usize, 10usize, 102usize, 14usize, 1usize, 138usize];
const FN_344_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 16usize, 138usize, 1usize, 1usize, 105usize, 102usize, 14usize];
const FN_345_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 13usize, 1usize, 14usize, 105usize, 2usize, 123usize, 102usize, 144usize, 82usize, 3usize];
const FN_346_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 82usize, 92usize, 107usize, 28usize];
const FN_347_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 82usize, 90usize, 107usize, 28usize];
const FN_348_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 122usize, 82usize, 1usize, 102usize, 144usize, 111usize];
const FN_349_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize];
const FN_350_CALLEES: &[usize] = &[0usize, 83usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 3usize, 0usize, 122usize];
const FN_351_CALLEES: &[usize] = &[0usize, 116usize, 122usize, 1usize, 0usize, 1usize, 0usize, 0usize, 0usize, 94usize, 83usize, 2usize, 6usize, 0usize, 92usize, 1usize, 2usize];
const FN_352_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 1usize, 92usize, 10usize, 11usize, 0usize, 3usize];
const FN_353_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 28usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 3usize, 1usize, 0usize, 0usize];
const FN_354_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 83usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize];
const FN_355_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 28usize, 83usize, 1usize, 0usize, 6usize, 0usize, 0usize, 2usize, 12usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 14usize, 105usize, 1usize, 102usize, 1usize, 28usize, 6usize, 0usize, 4usize, 138usize, 0usize, 2usize, 0usize, 1usize, 0usize];
const FN_357_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 1usize, 102usize, 144usize, 13usize, 14usize, 105usize, 2usize, 123usize, 1usize, 0usize];
const FN_358_CALLEES: &[usize] = &[0usize, 0usize, 123usize, 28usize, 138usize, 1usize, 16usize, 1usize, 105usize, 96usize, 1usize, 0usize, 7usize, 0usize, 13usize, 1usize, 3usize, 122usize, 83usize, 14usize, 0usize, 6usize, 12usize];
const FN_359_CALLEES: &[usize] = &[0usize, 0usize, 123usize, 28usize, 2usize, 3usize, 122usize, 0usize, 110usize, 1usize, 0usize, 0usize, 10usize, 1usize, 1usize];
const FN_360_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 1usize, 1usize, 0usize, 3usize, 1usize, 3usize, 0usize, 0usize, 123usize, 0usize];
const FN_361_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 122usize, 0usize, 112usize, 16usize, 3usize, 6usize, 1usize, 1usize, 105usize, 83usize, 1usize, 0usize, 6usize, 7usize, 0usize, 1usize, 2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 0usize, 83usize, 1usize, 0usize, 6usize, 12usize, 0usize, 3usize, 28usize, 1usize, 0usize, 123usize];
const FN_363_CALLEES: &[usize] = &[0usize, 122usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 28usize, 1usize, 0usize, 0usize, 0usize, 1usize, 7usize, 6usize, 102usize, 5usize, 2usize];
const FN_364_CALLEES: &[usize] = &[0usize, 126usize, 1usize, 0usize, 94usize, 2usize, 122usize, 0usize];
const FN_365_CALLEES: &[usize] = &[0usize, 126usize, 1usize, 0usize, 122usize, 0usize, 116usize, 1usize];
const FN_366_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 94usize, 83usize, 1usize, 2usize, 6usize, 0usize, 12usize, 95usize, 0usize, 1usize, 0usize, 3usize];
const FN_367_CALLEES: &[usize] = &[0usize, 28usize, 83usize, 1usize, 122usize, 2usize, 6usize, 0usize, 0usize, 12usize, 0usize, 3usize, 0usize];
const FN_368_CALLEES: &[usize] = &[0usize, 122usize, 2usize, 1usize, 1usize, 28usize, 0usize, 1usize, 0usize, 6usize, 102usize, 144usize];
const FN_369_CALLEES: &[usize] = &[0usize, 80usize];
const FN_370_CALLEES: &[usize] = &[102usize];
const FN_388_CALLEES: &[usize] = &[102usize];
const FN_398_CALLEES: &[usize] = &[102usize];
const FN_399_CALLEES: &[usize] = &[102usize];
const FN_402_CALLEES: &[usize] = &[102usize];
const FN_403_CALLEES: &[usize] = &[102usize];
const FN_405_CALLEES: &[usize] = &[102usize];
const FN_407_CALLEES: &[usize] = &[102usize];
const FN_408_CALLEES: &[usize] = &[102usize];
const FN_410_CALLEES: &[usize] = &[102usize];
const FN_415_CALLEES: &[usize] = &[102usize];
const FN_418_CALLEES: &[usize] = &[131usize];
const FN_420_CALLEES: &[usize] = &[102usize];
const FN_423_CALLEES: &[usize] = &[102usize];
const FN_424_CALLEES: &[usize] = &[135usize];
const FN_426_CALLEES: &[usize] = &[134usize];
const FN_427_CALLEES: &[usize] = &[102usize];
const FN_437_CALLEES: &[usize] = &[102usize];
const FN_438_CALLEES: &[usize] = &[102usize];
const FN_439_CALLEES: &[usize] = &[102usize];
const FN_440_CALLEES: &[usize] = &[102usize];
const FN_441_CALLEES: &[usize] = &[122usize, 143usize];
const FN_442_CALLEES: &[usize] = &[142usize];
const FN_443_CALLEES: &[usize] = &[102usize];
const FN_444_CALLEES: &[usize] = &[102usize];
const FN_445_CALLEES: &[usize] = &[102usize];
const FN_450_CALLEES: &[usize] = &[0usize, 102usize, 101usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8c0c35d66a80, step: None, globals: &[], callees: FN_365_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_4c31ffb472a1, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_3456973d7724, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_3456973d7724_step), globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_3b3c485b1ee6, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_3b3c485b1ee6_step), globals: &[], callees: FN_367_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_079a572b2a5b, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_04f79d5d9adf, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_04f79d5d9adf_step), globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_6253177d4e90, step: None, globals: &[], callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7_step), globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_92a5ea52efc9, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_c183a3e02598, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_c183a3e02598_step), globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_f6f227f7fe6e, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_34bf5e602359, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_34bf5e602359_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_b74de1f455fd, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_b74de1f455fd_step), globals: &[], callees: FN_368_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_1b2a624cff13, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_348_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_343_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_266_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_2d15de3de222, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_45d64a467d42, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_07db18e06fe5, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_07db18e06fe5_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_01c5f659c8ec, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_01c5f659c8ec_step), globals: &[], callees: FN_345_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_b5ec7337746b, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_331_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_238_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fe209c5586cd, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2aaeae48a362, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_922803e8dfe8, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3804ae0acb15, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b0e7b74973a2, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05e1f60998d4, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8adec88d2a0e, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30e5d26495ad, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e0bfecc4511c, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c37e22d5ea9, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5a859c017e0a, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_73cf63cf5de4, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8efe510c511d, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_424_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_438_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_443_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_445_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_bdc3932949a0, step: None, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2da8bf2f6b67, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_321_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_243_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_423_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_a146ad2e89e7, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_80590c7cc065, step: None, globals: &[], callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac_step), globals: &[], callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_99cbcc266eb4, step: None, globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_437_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1eeea372d6b1, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a5b67704aaef, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_66006b659e6a, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3e24d6682e9c, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d138fcd4188e, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e496e861a778, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4526cf51de46, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_281_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_440_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_450_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_031f3de91df6, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_RET_I32,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (2229905u128, [0x8b, 0x84, 0xb5, 0xcc, 0x4b, 0xe5, 0x84, 0xb3, 0x03, 0x8f, 0x32, 0x05, 0xe5, 0x34, 0x7b, 0xc1, 0x9a, 0x22, 0xd9, 0xf7, 0x9c, 0xb4, 0x85, 0x59, 0x01, 0x84, 0xb6, 0x77, 0x97, 0x74, 0x99, 0x82]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590028815",
    accounting_version: 2u32,
    wasm_sha256: [0xad, 0xea, 0xbf, 0x38, 0x07, 0x45, 0x17, 0x11, 0x4f, 0xe8, 0x74, 0xf7, 0xc1, 0x36, 0xd0, 0xee, 0xd9, 0xb4, 0x07, 0xae, 0xcf, 0x0c, 0xb2, 0x03, 0xb6, 0xf6, 0x0d, 0xa8, 0xad, 0x76, 0x0a, 0x9d],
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
    let g24: i32 = 256i32;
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
    vm.heap_ptr = g24;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23];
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
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

pub mod desc_4 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize, 40usize, 41usize, 42usize, 43usize, 44usize, 45usize, 46usize, 47usize, 48usize, 49usize, 50usize, 51usize, 52usize, 53usize, 54usize, 55usize, 56usize, 57usize, 58usize, 59usize, 60usize, 61usize, 62usize, 63usize, 64usize, 65usize, 66usize, 67usize, 68usize, 69usize, 70usize, 71usize, 72usize, 73usize, 74usize, 75usize, 76usize, 77usize, 78usize, 79usize, 80usize, 81usize, 82usize, 83usize, 84usize, 85usize, 86usize, 87usize, 88usize, 89usize, 90usize, 91usize, 92usize, 93usize, 94usize, 95usize, 96usize, 97usize, 98usize, 99usize, 100usize, 101usize, 102usize, 103usize, 104usize, 105usize, 106usize, 107usize, 108usize, 109usize, 110usize, 111usize, 112usize, 113usize, 114usize, 115usize, 116usize, 117usize, 118usize, 119usize, 120usize, 121usize, 122usize, 123usize, 124usize, 125usize, 126usize, 127usize, 128usize, 129usize, 130usize, 131usize, 132usize, 133usize, 134usize, 135usize, 136usize, 137usize, 138usize, 139usize, 140usize, 141usize, 142usize, 143usize, 144usize, 145usize, 146usize, 147usize, 148usize, 149usize, 150usize, 151usize, 152usize, 153usize, 154usize, 155usize, 156usize, 157usize, 158usize, 159usize, 160usize, 161usize, 162usize, 163usize, 164usize, 165usize, 166usize, 167usize, 168usize, 169usize, 170usize, 171usize, 172usize, 173usize, 174usize, 175usize, 176usize, 177usize, 178usize, 179usize, 180usize, 181usize, 182usize, 183usize, 184usize, 185usize, 186usize, 187usize, 188usize, 189usize, 190usize, 191usize, 192usize, 193usize, 194usize, 195usize, 196usize, 197usize, 198usize, 199usize, 200usize, 201usize, 202usize, 203usize, 204usize, 205usize, 206usize, 207usize, 208usize, 209usize, 210usize, 211usize, 212usize, 213usize, 214usize, 215usize, 216usize, 217usize, 218usize, 219usize, 220usize, 221usize, 222usize, 223usize, 224usize, 225usize, 226usize, 227usize, 228usize, 229usize, 230usize, 231usize, 232usize, 233usize, 234usize, 235usize, 236usize, 237usize, 238usize, 239usize, 240usize, 241usize, 242usize, 243usize, 244usize, 245usize, 246usize, 247usize, 248usize, 249usize, 250usize, 251usize, 252usize, 253usize, 254usize, 255usize, 256usize, 257usize, 258usize, 259usize, 260usize, 261usize, 262usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 269usize, 270usize, 271usize, 272usize, 273usize, 274usize, 275usize, 276usize, 277usize, 278usize, 279usize, 280usize, 281usize, 282usize, 283usize, 284usize, 285usize, 286usize, 287usize, 288usize, 289usize, 290usize, 291usize, 292usize, 293usize, 294usize, 295usize, 296usize, 297usize, 298usize, 299usize, 300usize, 301usize, 302usize, 303usize, 304usize, 305usize, 306usize, 307usize, 308usize, 309usize, 310usize, 311usize, 312usize, 313usize, 314usize, 315usize, 316usize, 317usize, 318usize, 319usize, 320usize, 321usize, 322usize, 323usize, 324usize, 325usize, 326usize, 327usize, 328usize, 329usize, 330usize, 331usize, 332usize, 333usize, 334usize, 335usize, 336usize, 337usize, 338usize, 339usize, 340usize, 341usize, 342usize, 343usize, 344usize, 345usize, 346usize, 347usize, 348usize, 349usize, 350usize, 351usize, 352usize, 353usize, 354usize, 355usize, 356usize, 357usize, 358usize, 359usize, 360usize, 361usize, 362usize, 363usize, 364usize, 365usize, 366usize, 367usize, 368usize, 369usize, 370usize, 371usize, 372usize, 373usize, 374usize, 375usize, 376usize, 377usize, 378usize, 379usize];
const FN_0_CALLEES: &[usize] = &[102usize];
const FN_1_CALLEES: &[usize] = &[0usize, 102usize];
const FN_2_CALLEES: &[usize] = &[0usize, 102usize];
const FN_3_CALLEES: &[usize] = &[0usize, 102usize];
const FN_4_CALLEES: &[usize] = &[0usize, 102usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 102usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 102usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 3usize, 102usize];
const FN_12_CALLEES: &[usize] = &[0usize, 115usize];
const FN_13_CALLEES: &[usize] = &[0usize, 115usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 102usize];
const FN_19_CALLEES: &[usize] = &[0usize, 102usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 102usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 115usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 102usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 102usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 102usize];
const FN_29_CALLEES: &[usize] = &[0usize, 102usize];
const FN_30_CALLEES: &[usize] = &[0usize, 102usize];
const FN_31_CALLEES: &[usize] = &[0usize, 102usize];
const FN_32_CALLEES: &[usize] = &[0usize, 102usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 116usize, 0usize, 102usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 116usize, 1usize, 102usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 102usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 102usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 116usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 116usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 117usize];
const FN_40_CALLEES: &[usize] = &[0usize, 117usize];
const FN_41_CALLEES: &[usize] = &[0usize, 117usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 116usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 116usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 115usize, 102usize, 2usize, 103usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 118usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 102usize];
const FN_47_CALLEES: &[usize] = &[0usize, 13usize];
const FN_48_CALLEES: &[usize] = &[0usize, 14usize];
const FN_49_CALLEES: &[usize] = &[0usize, 15usize];
const FN_50_CALLEES: &[usize] = &[0usize, 27usize];
const FN_51_CALLEES: &[usize] = &[0usize, 28usize];
const FN_52_CALLEES: &[usize] = &[0usize, 28usize];
const FN_53_CALLEES: &[usize] = &[0usize, 28usize];
const FN_54_CALLEES: &[usize] = &[0usize, 21usize];
const FN_55_CALLEES: &[usize] = &[0usize, 22usize];
const FN_56_CALLEES: &[usize] = &[0usize];
const FN_57_CALLEES: &[usize] = &[0usize, 102usize];
const FN_58_CALLEES: &[usize] = &[0usize, 102usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_62_CALLEES: &[usize] = &[0usize, 102usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 116usize, 117usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 14usize, 119usize, 0usize, 116usize, 117usize, 13usize, 9usize, 20usize, 104usize, 120usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 105usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 14usize, 0usize, 0usize, 105usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 26usize, 121usize, 1usize, 122usize, 123usize, 124usize, 0usize, 19usize, 17usize, 119usize, 117usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 26usize, 121usize, 102usize, 15usize, 125usize, 126usize, 123usize, 1usize, 0usize, 105usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 102usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 102usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 15usize, 26usize, 16usize, 19usize, 20usize, 105usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 15usize, 19usize, 105usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 115usize, 14usize, 15usize, 102usize, 13usize, 15usize, 14usize, 10usize, 117usize, 16usize, 20usize, 2usize, 27usize, 105usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 15usize, 2usize, 17usize, 26usize, 124usize, 117usize, 120usize, 2usize, 105usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 28usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 28usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 9usize, 1usize, 105usize, 11usize, 14usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 102usize, 28usize, 19usize, 13usize, 105usize, 15usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 20usize, 21usize, 9usize, 105usize, 116usize, 104usize, 14usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 102usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 102usize, 1usize, 5usize, 29usize, 9usize, 105usize, 116usize, 104usize, 120usize, 124usize, 14usize];
const FN_91_CALLEES: &[usize] = &[0usize, 26usize, 121usize, 122usize, 123usize, 124usize];
const FN_92_CALLEES: &[usize] = &[0usize, 102usize, 3usize, 127usize, 128usize, 9usize, 26usize, 18usize, 0usize, 105usize];
const FN_93_CALLEES: &[usize] = &[0usize, 102usize];
const FN_94_CALLEES: &[usize] = &[0usize, 102usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 102usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 102usize];
const FN_100_CALLEES: &[usize] = &[0usize, 102usize];
const FN_101_CALLEES: &[usize] = &[0usize, 102usize];
const FN_102_GLOBALS: &[usize] = &[372usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 102usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 102usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 102usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 102usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 102usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 102usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 102usize];
const FN_109_CALLEES: &[usize] = &[0usize, 129usize];
const FN_110_CALLEES: &[usize] = &[0usize, 129usize];
const FN_111_CALLEES: &[usize] = &[0usize];
const FN_112_CALLEES: &[usize] = &[0usize, 42usize];
const FN_113_CALLEES: &[usize] = &[0usize, 42usize];
const FN_114_CALLEES: &[usize] = &[0usize, 42usize];
const FN_115_CALLEES: &[usize] = &[0usize, 32usize, 6usize, 31usize];
const FN_116_CALLEES: &[usize] = &[0usize, 32usize, 7usize, 31usize];
const FN_117_CALLEES: &[usize] = &[0usize, 32usize, 8usize, 31usize];
const FN_118_GLOBALS: &[usize] = &[372usize];
const FN_118_CALLEES: &[usize] = &[0usize, 47usize];
const FN_119_GLOBALS: &[usize] = &[8usize];
const FN_119_CALLEES: &[usize] = &[0usize, 33usize, 32usize, 7usize];
const FN_120_GLOBALS: &[usize] = &[375usize, 372usize, 1usize];
const FN_120_CALLEES: &[usize] = &[0usize, 129usize, 102usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[372usize];
const FN_123_CALLEES: &[usize] = &[0usize, 129usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[372usize, 375usize, 374usize];
const FN_124_CALLEES: &[usize] = &[0usize, 129usize];
const FN_125_GLOBALS: &[usize] = &[372usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 102usize];
const FN_126_GLOBALS: &[usize] = &[372usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 102usize];
const FN_127_GLOBALS: &[usize] = &[372usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 102usize];
const FN_128_GLOBALS: &[usize] = &[372usize, 2usize, 375usize, 374usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 129usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[372usize, 2usize, 375usize, 374usize];
const FN_129_CALLEES: &[usize] = &[0usize, 129usize, 102usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 102usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 102usize];
const FN_132_CALLEES: &[usize] = &[0usize, 102usize];
const FN_133_CALLEES: &[usize] = &[0usize, 102usize];
const FN_134_CALLEES: &[usize] = &[0usize, 102usize];
const FN_135_GLOBALS: &[usize] = &[372usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 102usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[372usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 102usize, 0usize, 116usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[375usize];
const FN_140_CALLEES: &[usize] = &[0usize, 129usize];
const FN_141_CALLEES: &[usize] = &[0usize, 46usize];
const FN_142_CALLEES: &[usize] = &[0usize, 53usize];
const FN_143_CALLEES: &[usize] = &[0usize, 54usize];
const FN_144_CALLEES: &[usize] = &[0usize, 55usize];
const FN_145_CALLEES: &[usize] = &[0usize, 56usize];
const FN_146_CALLEES: &[usize] = &[0usize, 52usize, 57usize];
const FN_147_CALLEES: &[usize] = &[0usize, 57usize];
const FN_148_CALLEES: &[usize] = &[0usize, 58usize];
const FN_149_CALLEES: &[usize] = &[0usize, 62usize];
const FN_150_CALLEES: &[usize] = &[0usize, 63usize];
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 29usize, 4usize];
const FN_152_GLOBALS: &[usize] = &[377usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 102usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[377usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize];
const FN_155_GLOBALS: &[usize] = &[377usize];
const FN_155_CALLEES: &[usize] = &[0usize, 102usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 102usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 102usize, 29usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 102usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[372usize, 1usize, 375usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 102usize, 0usize, 115usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 102usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 102usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 27usize, 1usize, 10usize, 1usize, 0usize, 16usize, 105usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 29usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 106usize];
const FN_172_CALLEES: &[usize] = &[0usize, 130usize];
const FN_173_CALLEES: &[usize] = &[0usize, 130usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[377usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 102usize];
const FN_179_CALLEES: &[usize] = &[0usize, 102usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 29usize, 10usize, 16usize, 0usize, 105usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 29usize, 1usize, 2usize, 10usize, 16usize, 105usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 30usize, 29usize, 27usize, 0usize, 10usize, 1usize, 0usize, 105usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[377usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 27usize, 2usize, 29usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 102usize, 29usize, 30usize, 2usize, 1usize, 10usize, 1usize, 105usize, 53usize, 1usize, 116usize, 0usize, 0usize, 132usize, 27usize, 133usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[377usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[377usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 102usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 102usize];
const FN_191_CALLEES: &[usize] = &[0usize, 90usize, 73usize];
const FN_192_CALLEES: &[usize] = &[0usize];
const FN_193_CALLEES: &[usize] = &[0usize];
const FN_194_CALLEES: &[usize] = &[0usize];
const FN_195_CALLEES: &[usize] = &[0usize];
const FN_196_CALLEES: &[usize] = &[0usize, 54usize];
const FN_197_CALLEES: &[usize] = &[0usize, 91usize];
const FN_198_CALLEES: &[usize] = &[0usize, 92usize];
const FN_199_CALLEES: &[usize] = &[0usize, 92usize];
const FN_200_CALLEES: &[usize] = &[0usize, 93usize];
const FN_201_CALLEES: &[usize] = &[0usize, 13usize];
const FN_202_CALLEES: &[usize] = &[0usize, 28usize, 102usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 5usize, 102usize];
const FN_204_CALLEES: &[usize] = &[0usize, 102usize, 13usize, 28usize, 15usize, 1usize, 105usize, 2usize, 5usize, 134usize];
const FN_205_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 0usize, 1usize, 13usize, 17usize, 28usize, 105usize];
const FN_206_CALLEES: &[usize] = &[0usize, 12usize];
const FN_207_GLOBALS: &[usize] = &[25usize, 21usize, 22usize];
const FN_207_CALLEES: &[usize] = &[0usize, 19usize];
const FN_208_GLOBALS: &[usize] = &[27usize];
const FN_208_CALLEES: &[usize] = &[0usize, 2usize, 102usize, 1usize, 28usize, 19usize];
const FN_209_GLOBALS: &[usize] = &[38usize, 26usize];
const FN_209_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 1usize, 8usize];
const FN_210_GLOBALS: &[usize] = &[38usize, 5usize, 26usize, 27usize];
const FN_210_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 102usize, 15usize, 2usize, 5usize, 17usize, 105usize];
const FN_211_GLOBALS: &[usize] = &[38usize, 26usize, 27usize];
const FN_211_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 15usize, 2usize, 5usize, 17usize, 105usize];
const FN_212_GLOBALS: &[usize] = &[38usize, 26usize];
const FN_212_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 19usize, 1usize, 5usize, 15usize, 8usize, 102usize, 105usize];
const FN_213_CALLEES: &[usize] = &[0usize, 28usize, 1usize, 13usize, 17usize, 105usize];
const FN_214_CALLEES: &[usize] = &[0usize, 76usize, 13usize, 2usize, 1usize, 15usize, 105usize, 1usize, 5usize, 136usize, 102usize];
const FN_215_CALLEES: &[usize] = &[0usize, 104usize];
const FN_216_CALLEES: &[usize] = &[0usize];
const FN_217_GLOBALS: &[usize] = &[5usize];
const FN_217_CALLEES: &[usize] = &[0usize, 23usize, 107usize, 24usize, 102usize, 74usize];
const FN_218_CALLEES: &[usize] = &[0usize, 107usize];
const FN_219_GLOBALS: &[usize] = &[27usize, 38usize, 26usize, 25usize];
const FN_219_CALLEES: &[usize] = &[0usize, 102usize, 1usize, 28usize, 19usize, 1usize, 73usize, 0usize, 0usize, 2usize];
const FN_220_CALLEES: &[usize] = &[0usize, 24usize, 98usize, 23usize];
const FN_221_CALLEES: &[usize] = &[0usize, 2usize];
const FN_222_CALLEES: &[usize] = &[0usize, 2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 0usize, 102usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 102usize];
const FN_225_CALLEES: &[usize] = &[0usize, 102usize];
const FN_226_CALLEES: &[usize] = &[0usize, 102usize];
const FN_227_CALLEES: &[usize] = &[0usize, 102usize];
const FN_228_CALLEES: &[usize] = &[0usize, 0usize, 102usize, 1usize, 0usize];
const FN_229_CALLEES: &[usize] = &[0usize, 102usize, 1usize];
const FN_230_CALLEES: &[usize] = &[0usize, 15usize];
const FN_231_CALLEES: &[usize] = &[0usize, 14usize, 15usize];
const FN_232_CALLEES: &[usize] = &[0usize, 15usize, 15usize];
const FN_233_GLOBALS: &[usize] = &[90usize, 91usize];
const FN_233_CALLEES: &[usize] = &[0usize, 1usize];
const FN_234_CALLEES: &[usize] = &[0usize, 25usize, 17usize];
const FN_235_CALLEES: &[usize] = &[0usize, 38usize, 17usize];
const FN_236_CALLEES: &[usize] = &[0usize, 26usize, 17usize];
const FN_237_CALLEES: &[usize] = &[0usize, 5usize, 7usize];
const FN_238_CALLEES: &[usize] = &[0usize, 2usize, 17usize];
const FN_239_CALLEES: &[usize] = &[0usize, 1usize, 17usize];
const FN_240_CALLEES: &[usize] = &[0usize, 102usize, 9usize, 11usize, 137usize, 14usize, 2usize, 31usize, 105usize];
const FN_241_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 102usize, 8usize, 127usize];
const FN_242_CALLEES: &[usize] = &[0usize, 9usize, 14usize, 28usize, 11usize, 0usize, 1usize, 105usize];
const FN_243_GLOBALS: &[usize] = &[84usize, 66usize, 89usize, 86usize, 46usize, 85usize, 67usize];
const FN_243_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 28usize, 39usize, 17usize, 1usize];
const FN_244_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize];
const FN_245_GLOBALS: &[usize] = &[90usize, 91usize];
const FN_245_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 102usize];
const FN_246_GLOBALS: &[usize] = &[72usize];
const FN_246_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 0usize, 102usize, 1usize, 2usize];
const FN_247_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 102usize];
const FN_248_GLOBALS: &[usize] = &[49usize];
const FN_248_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 11usize, 0usize, 102usize, 2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 102usize];
const FN_250_GLOBALS: &[usize] = &[89usize, 86usize, 67usize];
const FN_250_CALLEES: &[usize] = &[0usize, 0usize, 28usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 15usize, 105usize, 102usize];
const FN_251_GLOBALS: &[usize] = &[44usize, 46usize, 191usize, 336usize, 337usize, 355usize, 362usize];
const FN_251_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 20usize, 19usize];
const FN_252_GLOBALS: &[usize] = &[44usize, 38usize, 45usize];
const FN_252_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 2usize, 16usize];
const FN_253_GLOBALS: &[usize] = &[44usize, 191usize, 46usize, 359usize, 336usize, 337usize, 357usize, 358usize, 355usize, 17usize, 67usize, 68usize, 356usize, 362usize];
const FN_253_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 1usize, 20usize, 21usize, 81usize, 102usize, 19usize, 0usize, 1usize, 13usize, 2usize, 13usize, 15usize, 105usize, 12usize];
const FN_254_CALLEES: &[usize] = &[0usize, 102usize, 138usize];
const FN_255_GLOBALS: &[usize] = &[287usize, 292usize, 295usize, 306usize, 322usize, 329usize, 332usize, 335usize, 345usize, 348usize, 351usize, 354usize];
const FN_255_CALLEES: &[usize] = &[0usize, 19usize];
const FN_256_GLOBALS: &[usize] = &[281usize, 286usize, 290usize, 291usize, 296usize, 303usize, 309usize, 316usize, 321usize, 323usize, 324usize, 326usize, 333usize, 334usize, 341usize, 343usize, 347usize, 352usize, 353usize];
const FN_256_CALLEES: &[usize] = &[0usize, 19usize];
const FN_257_GLOBALS: &[usize] = &[327usize, 328usize];
const FN_257_CALLEES: &[usize] = &[0usize, 19usize];
const FN_258_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 1usize, 0usize];
const FN_259_GLOBALS: &[usize] = &[225usize, 51usize, 226usize, 227usize, 228usize, 229usize, 72usize, 269usize];
const FN_259_CALLEES: &[usize] = &[0usize, 0usize, 9usize, 10usize, 16usize, 11usize, 13usize, 1usize, 28usize, 19usize, 1usize, 102usize, 15usize, 0usize, 17usize, 113usize, 105usize, 2usize];
const FN_260_GLOBALS: &[usize] = &[90usize, 91usize, 266usize, 267usize, 269usize, 270usize, 17usize, 26usize, 338usize, 339usize, 235usize, 239usize, 240usize, 310usize, 311usize, 340usize, 222usize, 72usize, 218usize, 219usize, 221usize, 223usize, 260usize, 231usize, 232usize, 233usize, 234usize, 263usize, 264usize, 265usize, 268usize, 304usize, 305usize, 280usize, 287usize, 292usize, 295usize, 306usize, 345usize, 275usize, 279usize, 281usize, 286usize, 288usize, 291usize, 296usize, 303usize, 307usize, 309usize, 341usize, 343usize, 308usize, 344usize];
const FN_260_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 1usize, 5usize, 6usize, 16usize, 13usize, 15usize, 2usize, 0usize, 12usize, 11usize, 10usize, 4usize, 5usize];
const FN_261_GLOBALS: &[usize] = &[38usize, 223usize, 224usize];
const FN_261_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_262_GLOBALS: &[usize] = &[214usize, 215usize, 216usize, 72usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 28usize, 19usize, 1usize, 14usize, 84usize, 0usize, 13usize, 12usize, 11usize, 15usize, 105usize];
const FN_263_GLOBALS: &[usize] = &[213usize];
const FN_263_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 105usize, 102usize];
const FN_264_GLOBALS: &[usize] = &[242usize];
const FN_264_CALLEES: &[usize] = &[0usize, 0usize, 19usize, 13usize, 1usize, 28usize, 19usize, 1usize, 0usize, 102usize, 105usize];
const FN_265_CALLEES: &[usize] = &[0usize, 135usize];
const FN_266_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 135usize, 1usize, 102usize, 15usize];
const FN_267_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 5usize];
const FN_268_CALLEES: &[usize] = &[0usize, 108usize, 32usize, 135usize, 1usize, 102usize, 15usize];
const FN_269_CALLEES: &[usize] = &[0usize, 32usize, 122usize, 1usize, 102usize, 8usize, 127usize, 15usize];
const FN_270_CALLEES: &[usize] = &[0usize, 122usize, 102usize];
const FN_271_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 102usize];
const FN_272_CALLEES: &[usize] = &[0usize, 3usize, 7usize, 28usize, 0usize, 5usize, 2usize, 0usize];
const FN_273_GLOBALS: &[usize] = &[356usize, 336usize, 355usize, 66usize, 44usize, 52usize, 45usize, 68usize, 67usize];
const FN_273_CALLEES: &[usize] = &[0usize, 122usize, 3usize, 1usize, 0usize, 2usize, 28usize, 1usize, 123usize, 125usize, 126usize, 139usize, 0usize];
const FN_274_GLOBALS: &[usize] = &[239usize, 240usize, 338usize, 339usize, 356usize, 235usize, 68usize, 236usize];
const FN_274_CALLEES: &[usize] = &[0usize, 122usize, 4usize, 0usize, 1usize, 0usize, 3usize, 28usize, 0usize, 0usize, 1usize, 0usize];
const FN_275_CALLEES: &[usize] = &[0usize, 28usize, 135usize, 10usize, 102usize, 1usize, 138usize, 126usize, 140usize, 137usize];
const FN_276_CALLEES: &[usize] = &[0usize, 126usize, 82usize, 125usize, 13usize, 122usize, 15usize, 105usize, 102usize, 0usize];
const FN_277_CALLEES: &[usize] = &[0usize, 122usize, 82usize, 28usize, 123usize, 1usize];
const FN_278_CALLEES: &[usize] = &[0usize, 28usize, 4usize, 1usize];
const FN_279_CALLEES: &[usize] = &[0usize, 122usize, 125usize, 126usize, 139usize, 1usize, 1usize];
const FN_280_CALLEES: &[usize] = &[0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 22usize, 102usize, 141usize, 0usize, 11usize, 16usize, 122usize, 28usize, 10usize, 105usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 102usize, 0usize, 1usize];
const FN_283_CALLEES: &[usize] = &[0usize, 100usize, 114usize, 8usize, 13usize, 17usize, 0usize, 105usize, 2usize, 4usize, 102usize];
const FN_284_CALLEES: &[usize] = &[0usize, 125usize, 126usize];
const FN_285_CALLEES: &[usize] = &[0usize, 125usize, 126usize];
const FN_286_CALLEES: &[usize] = &[0usize, 122usize];
const FN_287_CALLEES: &[usize] = &[0usize, 142usize, 122usize, 28usize, 91usize, 125usize, 126usize];
const FN_288_CALLEES: &[usize] = &[0usize, 122usize, 142usize];
const FN_289_CALLEES: &[usize] = &[0usize, 122usize, 142usize];
const FN_290_CALLEES: &[usize] = &[0usize, 135usize, 2usize, 28usize, 138usize, 122usize];
const FN_291_CALLEES: &[usize] = &[0usize, 2usize, 28usize, 123usize, 110usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 28usize, 135usize, 6usize, 10usize, 102usize, 1usize, 2usize, 138usize, 82usize, 117usize, 122usize];
const FN_293_CALLEES: &[usize] = &[0usize, 82usize];
const FN_294_GLOBALS: &[usize] = &[327usize, 328usize];
const FN_294_CALLEES: &[usize] = &[0usize, 122usize, 82usize, 93usize, 107usize, 28usize, 1usize, 13usize, 15usize, 105usize, 102usize, 2usize, 125usize, 126usize, 1usize, 5usize, 111usize, 3usize, 1usize, 19usize, 109usize, 0usize, 123usize, 138usize, 2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 122usize];
const FN_296_CALLEES: &[usize] = &[0usize, 122usize];
const FN_297_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 0usize, 17usize];
const FN_298_CALLEES: &[usize] = &[0usize, 94usize, 0usize, 0usize, 17usize];
const FN_299_GLOBALS: &[usize] = &[235usize, 68usize, 222usize, 72usize, 236usize];
const FN_299_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 4usize, 7usize, 0usize];
const FN_300_GLOBALS: &[usize] = &[235usize, 68usize, 236usize];
const FN_300_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 4usize, 94usize, 0usize];
const FN_301_GLOBALS: &[usize] = &[222usize, 72usize];
const FN_301_CALLEES: &[usize] = &[0usize, 1usize, 7usize];
const FN_302_GLOBALS: &[usize] = &[231usize, 232usize];
const FN_302_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_303_GLOBALS: &[usize] = &[231usize, 232usize];
const FN_303_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_304_GLOBALS: &[usize] = &[231usize, 232usize];
const FN_304_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_305_CALLEES: &[usize] = &[0usize, 126usize, 122usize, 125usize];
const FN_306_GLOBALS: &[usize] = &[239usize, 338usize, 339usize, 240usize];
const FN_306_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 4usize, 3usize, 0usize, 29usize, 0usize, 3usize, 0usize, 17usize];
const FN_307_GLOBALS: &[usize] = &[233usize, 219usize, 72usize, 263usize, 303usize, 296usize, 301usize, 235usize, 68usize, 304usize, 236usize, 234usize];
const FN_307_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 109usize, 0usize, 5usize, 0usize, 83usize, 94usize, 1usize, 3usize, 7usize, 92usize, 13usize, 0usize, 0usize, 0usize, 17usize, 0usize, 4usize, 1usize];
const FN_308_GLOBALS: &[usize] = &[295usize, 306usize, 345usize, 287usize, 292usize, 294usize, 293usize, 322usize, 233usize, 219usize, 72usize, 263usize, 298usize, 235usize, 68usize, 280usize, 236usize, 234usize, 329usize, 331usize, 310usize, 330usize, 332usize, 335usize, 348usize, 349usize, 350usize, 351usize, 354usize];
const FN_308_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 0usize, 19usize, 2usize, 126usize, 0usize, 83usize, 1usize, 94usize, 3usize, 7usize, 13usize, 11usize, 1usize, 0usize, 4usize, 0usize];
const FN_309_GLOBALS: &[usize] = &[296usize, 297usize, 298usize, 299usize, 309usize, 341usize, 343usize, 233usize, 219usize, 72usize, 234usize, 316usize, 318usize, 319usize, 321usize, 323usize, 324usize, 326usize, 333usize, 334usize, 347usize, 352usize, 353usize];
const FN_309_CALLEES: &[usize] = &[0usize, 19usize, 2usize, 0usize, 3usize, 122usize, 83usize, 1usize, 0usize, 7usize, 0usize, 1usize, 2usize, 4usize, 0usize, 0usize, 3usize, 1usize];
const FN_310_GLOBALS: &[usize] = &[233usize, 219usize, 72usize, 234usize, 327usize, 263usize, 296usize, 301usize, 306usize, 235usize, 68usize, 308usize, 236usize, 328usize];
const FN_310_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 0usize, 83usize, 1usize, 0usize, 7usize, 19usize, 0usize, 3usize, 13usize, 0usize, 4usize, 1usize, 5usize];
const FN_311_CALLEES: &[usize] = &[0usize, 28usize, 138usize, 1usize];
const FN_312_CALLEES: &[usize] = &[0usize, 28usize, 138usize, 1usize];
const FN_313_GLOBALS: &[usize] = &[233usize, 219usize, 72usize, 310usize, 234usize];
const FN_313_CALLEES: &[usize] = &[0usize, 1usize, 142usize, 1usize, 1usize, 0usize, 7usize, 13usize, 0usize, 102usize, 144usize, 0usize];
const FN_314_GLOBALS: &[usize] = &[310usize, 311usize];
const FN_314_CALLEES: &[usize] = &[0usize, 126usize, 5usize, 6usize, 122usize, 28usize, 1usize, 0usize, 0usize, 1usize, 0usize, 2usize, 3usize, 123usize, 1usize, 1usize, 0usize, 3usize, 125usize, 3usize, 4usize, 4usize];
const FN_315_GLOBALS: &[usize] = &[223usize, 225usize, 226usize, 228usize, 338usize, 339usize, 229usize, 72usize, 230usize, 227usize, 224usize];
const FN_315_CALLEES: &[usize] = &[0usize, 1usize, 122usize, 1usize, 4usize, 6usize, 0usize, 7usize, 1usize, 13usize, 17usize, 102usize, 15usize, 82usize, 2usize, 28usize, 123usize, 0usize, 105usize];
const FN_316_GLOBALS: &[usize] = &[237usize, 238usize, 212usize, 214usize, 72usize, 215usize, 217usize, 216usize, 213usize];
const FN_316_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 4usize, 6usize, 7usize, 0usize, 3usize, 82usize, 102usize, 2usize, 1usize, 0usize, 15usize, 105usize, 28usize, 2usize, 1usize, 9usize, 138usize, 8usize, 17usize];
const FN_317_GLOBALS: &[usize] = &[212usize, 241usize];
const FN_317_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 28usize, 19usize, 20usize, 15usize, 21usize, 105usize];
const FN_318_CALLEES: &[usize] = &[0usize, 97usize, 89usize, 13usize, 28usize, 1usize, 5usize, 17usize, 1usize, 105usize];
const FN_319_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 102usize, 82usize];
const FN_320_CALLEES: &[usize] = &[0usize, 28usize, 138usize, 1usize];
const FN_321_GLOBALS: &[usize] = &[295usize, 310usize, 298usize];
const FN_321_CALLEES: &[usize] = &[0usize, 122usize, 1usize, 13usize, 0usize, 0usize];
const FN_322_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 0usize, 0usize, 102usize, 1usize, 105usize, 0usize];
const FN_323_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 102usize, 138usize, 82usize, 13usize, 15usize, 105usize];
const FN_324_CALLEES: &[usize] = &[0usize, 102usize, 2usize, 1usize, 26usize, 125usize, 126usize, 137usize, 123usize];
const FN_325_CALLEES: &[usize] = &[0usize, 122usize, 13usize, 15usize, 105usize, 102usize, 19usize, 0usize];
const FN_326_GLOBALS: &[usize] = &[38usize, 260usize, 261usize];
const FN_326_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 28usize, 19usize, 1usize, 2usize];
const FN_327_GLOBALS: &[usize] = &[225usize, 51usize, 232usize];
const FN_327_CALLEES: &[usize] = &[0usize, 1usize, 16usize, 13usize, 1usize, 28usize, 19usize, 11usize, 102usize, 15usize, 0usize, 17usize, 8usize, 127usize, 0usize, 113usize, 105usize, 1usize, 0usize];
const FN_328_GLOBALS: &[usize] = &[260usize, 232usize];
const FN_328_CALLEES: &[usize] = &[0usize, 1usize, 28usize, 19usize, 23usize, 12usize, 13usize, 1usize, 17usize, 15usize, 0usize, 102usize, 105usize, 0usize];
const FN_329_GLOBALS: &[usize] = &[273usize, 72usize];
const FN_329_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 1usize, 28usize, 19usize, 1usize, 11usize, 81usize, 102usize, 0usize, 16usize, 15usize, 0usize, 1usize, 105usize, 0usize];
const FN_330_GLOBALS: &[usize] = &[90usize, 91usize, 17usize, 26usize, 42usize, 46usize, 191usize, 258usize, 338usize, 339usize, 235usize, 310usize, 311usize, 340usize, 222usize, 72usize];
const FN_330_CALLEES: &[usize] = &[0usize, 19usize, 102usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 74usize, 28usize, 11usize, 85usize, 16usize, 13usize, 1usize, 1usize, 17usize, 15usize, 105usize, 13usize, 15usize, 2usize, 0usize, 10usize, 12usize, 2usize];
const FN_331_GLOBALS: &[usize] = &[218usize, 72usize, 219usize, 221usize, 223usize, 231usize, 233usize, 234usize, 263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 270usize];
const FN_331_CALLEES: &[usize] = &[0usize, 19usize, 16usize, 11usize, 1usize, 102usize, 28usize, 1usize, 17usize, 0usize, 1usize, 0usize, 10usize, 18usize, 24usize, 13usize, 15usize, 105usize, 2usize, 1usize];
const FN_332_GLOBALS: &[usize] = &[325usize, 247usize, 248usize, 312usize, 313usize, 253usize, 72usize, 254usize, 255usize, 256usize, 257usize, 314usize, 315usize, 274usize, 271usize];
const FN_332_CALLEES: &[usize] = &[0usize, 86usize, 17usize, 102usize, 1usize, 87usize, 88usize, 19usize, 16usize, 0usize, 1usize, 0usize, 12usize, 13usize, 1usize, 28usize, 1usize, 0usize, 11usize, 15usize, 105usize, 25usize];
const FN_333_GLOBALS: &[usize] = &[38usize, 49usize, 42usize, 26usize, 17usize, 226usize, 227usize, 223usize, 224usize, 269usize, 231usize, 260usize];
const FN_333_CALLEES: &[usize] = &[0usize, 28usize, 19usize, 1usize, 102usize, 11usize, 4usize, 6usize, 5usize, 2usize, 1usize, 12usize, 0usize, 0usize, 15usize];
const FN_334_GLOBALS: &[usize] = &[237usize, 238usize, 219usize, 220usize, 223usize, 225usize];
const FN_334_CALLEES: &[usize] = &[0usize, 19usize, 1usize, 9usize, 10usize, 11usize, 13usize, 1usize, 28usize, 16usize, 102usize, 15usize, 105usize, 3usize, 2usize, 0usize, 0usize];
const FN_335_GLOBALS: &[usize] = &[243usize, 244usize, 245usize, 250usize, 251usize, 72usize, 219usize, 220usize, 223usize];
const FN_335_CALLEES: &[usize] = &[0usize, 19usize, 1usize, 9usize, 10usize, 16usize, 11usize, 102usize, 15usize, 13usize, 1usize, 28usize, 0usize, 105usize, 81usize, 17usize, 18usize];
const FN_336_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 28usize, 10usize, 138usize, 1usize, 19usize, 15usize, 102usize, 82usize, 105usize];
const FN_337_CALLEES: &[usize] = &[0usize, 28usize, 135usize, 10usize, 102usize, 15usize, 1usize, 138usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 138usize, 10usize, 1usize, 1usize, 105usize, 15usize];
const FN_339_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 102usize, 1usize, 15usize, 105usize, 138usize, 1usize, 122usize, 82usize, 0usize];
const FN_340_CALLEES: &[usize] = &[0usize, 28usize, 10usize, 102usize, 32usize, 138usize, 1usize, 1usize, 122usize, 7usize, 15usize, 13usize, 105usize, 2usize, 123usize, 143usize, 5usize, 8usize, 127usize, 99usize, 19usize];
const FN_341_CALLEES: &[usize] = &[0usize, 128usize, 28usize, 135usize, 33usize, 1usize, 138usize];
const FN_342_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 135usize, 33usize, 1usize, 138usize, 10usize, 0usize];
const FN_343_CALLEES: &[usize] = &[0usize, 28usize, 34usize, 33usize, 32usize, 0usize, 2usize, 1usize, 13usize, 102usize, 15usize, 105usize];
const FN_344_CALLEES: &[usize] = &[0usize, 28usize, 135usize, 10usize, 102usize, 15usize, 1usize, 138usize];
const FN_345_CALLEES: &[usize] = &[0usize, 13usize, 28usize, 10usize, 17usize, 138usize, 1usize, 1usize, 105usize, 102usize, 15usize];
const FN_346_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 13usize, 1usize, 15usize, 105usize, 2usize, 123usize, 102usize, 144usize, 82usize, 3usize];
const FN_347_GLOBALS: &[usize] = &[287usize, 292usize, 294usize, 295usize, 306usize, 335usize, 322usize, 329usize, 332usize, 345usize, 348usize, 349usize, 350usize, 351usize, 354usize];
const FN_347_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 82usize, 19usize, 92usize, 107usize, 28usize];
const FN_348_GLOBALS: &[usize] = &[281usize, 286usize, 290usize, 291usize, 296usize, 303usize, 309usize, 316usize, 318usize, 319usize, 321usize, 323usize, 324usize, 326usize, 333usize, 334usize, 341usize, 342usize, 343usize, 347usize, 352usize, 353usize];
const FN_348_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 82usize, 19usize, 90usize, 107usize, 28usize];
const FN_349_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 122usize, 82usize, 1usize, 102usize, 144usize, 111usize];
const FN_350_GLOBALS: &[usize] = &[316usize, 317usize, 219usize, 72usize, 263usize, 300usize, 284usize, 286usize, 277usize, 304usize, 296usize, 303usize, 301usize, 235usize, 68usize, 236usize];
const FN_350_CALLEES: &[usize] = &[0usize, 19usize, 83usize, 1usize, 3usize, 7usize, 2usize, 13usize, 0usize, 1usize, 0usize, 0usize, 0usize, 17usize, 0usize, 4usize];
const FN_351_GLOBALS: &[usize] = &[316usize, 219usize, 72usize, 281usize, 263usize, 303usize, 317usize, 235usize, 68usize, 282usize, 236usize, 298usize, 301usize, 278usize, 283usize, 277usize, 304usize];
const FN_351_CALLEES: &[usize] = &[0usize, 19usize, 83usize, 1usize, 3usize, 7usize, 13usize, 0usize, 1usize, 0usize, 4usize, 0usize, 122usize];
const FN_352_GLOBALS: &[usize] = &[318usize, 231usize, 310usize, 232usize, 233usize, 219usize, 72usize, 234usize];
const FN_352_CALLEES: &[usize] = &[0usize, 116usize, 122usize, 1usize, 0usize, 19usize, 1usize, 0usize, 0usize, 0usize, 94usize, 83usize, 3usize, 7usize, 0usize, 92usize, 1usize, 2usize];
const FN_353_GLOBALS: &[usize] = &[319usize, 320usize, 233usize, 219usize, 72usize, 263usize, 298usize, 296usize, 235usize, 68usize, 278usize, 236usize, 321usize, 279usize, 303usize, 302usize, 281usize, 282usize, 234usize];
const FN_353_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 19usize, 94usize, 83usize, 1usize, 3usize, 7usize, 0usize, 13usize, 0usize, 1usize, 92usize, 11usize, 12usize, 0usize, 4usize, 2usize];
const FN_354_GLOBALS: &[usize] = &[326usize, 233usize, 219usize, 72usize, 263usize, 300usize, 306usize, 235usize, 68usize, 307usize, 236usize, 234usize, 333usize, 310usize];
const FN_354_CALLEES: &[usize] = &[0usize, 19usize, 122usize, 0usize, 28usize, 83usize, 1usize, 3usize, 7usize, 0usize, 13usize, 0usize, 4usize, 1usize, 0usize, 0usize];
const FN_355_GLOBALS: &[usize] = &[233usize, 219usize, 72usize, 306usize, 337usize, 340usize, 263usize, 298usize, 218usize, 264usize, 300usize, 342usize, 308usize, 275usize, 221usize, 234usize, 296usize, 301usize, 276usize, 345usize];
const FN_355_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 83usize, 1usize, 0usize, 7usize, 0usize, 3usize, 13usize, 0usize];
const FN_356_GLOBALS: &[usize] = &[233usize, 219usize, 72usize, 337usize, 340usize, 218usize, 264usize, 300usize, 306usize, 263usize, 302usize, 343usize, 270usize, 307usize, 221usize, 275usize, 234usize, 345usize];
const FN_356_CALLEES: &[usize] = &[0usize, 122usize, 0usize, 28usize, 83usize, 1usize, 0usize, 7usize, 0usize, 0usize, 3usize, 13usize];
const FN_357_GLOBALS: &[usize] = &[231usize, 338usize, 339usize, 232usize];
const FN_357_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 15usize, 105usize, 1usize, 102usize, 1usize, 28usize, 7usize, 0usize, 5usize, 138usize, 0usize, 2usize, 0usize, 1usize, 0usize];
const FN_358_GLOBALS: &[usize] = &[233usize, 234usize];
const FN_358_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 1usize, 102usize, 144usize, 13usize, 15usize, 105usize, 2usize, 123usize, 1usize, 0usize];
const FN_359_GLOBALS: &[usize] = &[239usize, 240usize, 233usize, 234usize, 219usize, 72usize];
const FN_359_CALLEES: &[usize] = &[0usize, 0usize, 123usize, 28usize, 138usize, 1usize, 16usize, 1usize, 105usize, 96usize, 1usize, 0usize, 7usize, 0usize, 13usize, 1usize, 3usize, 122usize, 83usize, 15usize, 0usize, 7usize, 13usize];
const FN_360_GLOBALS: &[usize] = &[239usize, 240usize];
const FN_360_CALLEES: &[usize] = &[0usize, 0usize, 123usize, 28usize, 2usize, 3usize, 122usize, 0usize, 110usize, 1usize, 0usize, 0usize, 10usize, 1usize, 1usize];
const FN_361_GLOBALS: &[usize] = &[235usize, 68usize, 236usize, 233usize, 234usize, 239usize, 240usize, 310usize];
const FN_361_CALLEES: &[usize] = &[0usize, 122usize, 28usize, 1usize, 1usize, 0usize, 4usize, 1usize, 3usize, 0usize, 0usize, 123usize, 0usize];
const FN_362_GLOBALS: &[usize] = &[233usize, 219usize, 72usize, 269usize, 263usize, 234usize];
const FN_362_CALLEES: &[usize] = &[0usize, 28usize, 3usize, 122usize, 0usize, 112usize, 16usize, 3usize, 6usize, 1usize, 1usize, 105usize, 83usize, 1usize, 0usize, 7usize, 7usize, 0usize, 1usize, 2usize];
const FN_363_GLOBALS: &[usize] = &[233usize, 219usize, 72usize, 263usize, 295usize, 310usize, 268usize, 235usize, 68usize, 236usize, 270usize, 234usize];
const FN_363_CALLEES: &[usize] = &[0usize, 3usize, 122usize, 0usize, 83usize, 1usize, 0usize, 7usize, 13usize, 0usize, 4usize, 28usize, 1usize, 0usize, 123usize];
const FN_364_GLOBALS: &[usize] = &[338usize, 356usize, 239usize, 240usize, 339usize, 235usize, 68usize, 236usize, 310usize, 311usize, 340usize, 222usize, 72usize, 218usize, 219usize, 221usize];
const FN_364_CALLEES: &[usize] = &[0usize, 122usize, 4usize, 0usize, 27usize, 17usize, 1usize, 0usize, 0usize, 28usize, 1usize, 0usize, 0usize, 0usize, 1usize, 8usize, 7usize, 102usize, 6usize, 2usize];
const FN_365_GLOBALS: &[usize] = &[304usize];
const FN_365_CALLEES: &[usize] = &[0usize, 126usize, 1usize, 0usize, 94usize, 3usize, 122usize, 0usize];
const FN_366_GLOBALS: &[usize] = &[281usize, 286usize, 282usize, 283usize, 284usize, 285usize, 290usize, 291usize, 300usize, 303usize];
const FN_366_CALLEES: &[usize] = &[0usize, 19usize, 126usize, 2usize, 0usize, 122usize, 0usize, 116usize, 1usize];
const FN_367_GLOBALS: &[usize] = &[323usize, 233usize, 219usize, 72usize, 263usize, 303usize, 235usize, 68usize, 236usize, 234usize];
const FN_367_CALLEES: &[usize] = &[0usize, 122usize, 19usize, 0usize, 94usize, 83usize, 1usize, 3usize, 7usize, 0usize, 13usize, 95usize, 0usize, 1usize, 0usize, 4usize, 2usize];
const FN_368_GLOBALS: &[usize] = &[233usize, 219usize, 72usize, 263usize, 300usize, 306usize, 344usize, 235usize, 68usize, 236usize, 234usize];
const FN_368_CALLEES: &[usize] = &[0usize, 28usize, 83usize, 1usize, 122usize, 3usize, 7usize, 0usize, 0usize, 13usize, 0usize, 4usize, 0usize];
const FN_369_GLOBALS: &[usize] = &[263usize, 264usize, 265usize, 266usize, 267usize, 268usize, 72usize, 270usize];
const FN_369_CALLEES: &[usize] = &[0usize, 122usize, 2usize, 1usize, 1usize, 28usize, 0usize, 1usize, 0usize, 7usize, 102usize, 144usize];
const FN_370_CALLEES: &[usize] = &[0usize, 80usize];
const FN_371_CALLEES: &[usize] = &[102usize];
const FN_389_CALLEES: &[usize] = &[102usize];
const FN_399_CALLEES: &[usize] = &[102usize];
const FN_400_CALLEES: &[usize] = &[102usize];
const FN_403_CALLEES: &[usize] = &[102usize];
const FN_404_CALLEES: &[usize] = &[102usize];
const FN_406_CALLEES: &[usize] = &[102usize];
const FN_408_CALLEES: &[usize] = &[102usize];
const FN_409_CALLEES: &[usize] = &[102usize];
const FN_411_CALLEES: &[usize] = &[102usize];
const FN_416_CALLEES: &[usize] = &[102usize];
const FN_419_CALLEES: &[usize] = &[131usize];
const FN_421_CALLEES: &[usize] = &[102usize];
const FN_424_CALLEES: &[usize] = &[102usize];
const FN_425_CALLEES: &[usize] = &[135usize];
const FN_427_CALLEES: &[usize] = &[134usize];
const FN_428_CALLEES: &[usize] = &[102usize];
const FN_438_CALLEES: &[usize] = &[102usize];
const FN_439_CALLEES: &[usize] = &[102usize];
const FN_440_CALLEES: &[usize] = &[102usize];
const FN_441_CALLEES: &[usize] = &[102usize];
const FN_442_CALLEES: &[usize] = &[122usize, 143usize];
const FN_443_CALLEES: &[usize] = &[142usize];
const FN_444_CALLEES: &[usize] = &[102usize];
const FN_445_CALLEES: &[usize] = &[102usize];
const FN_446_CALLEES: &[usize] = &[102usize];
const FN_451_CALLEES: &[usize] = &[0usize, 102usize, 101usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_dc61c6546b51, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_dc61c6546b51_step), globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_989c8748b7c2, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_989c8748b7c2_step), globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_674c26b5ec5b, step: None, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_90e1b4fcbfd8, step: None, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c62d9f4d0626, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_c62d9f4d0626_step), globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_63e136535061, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_63e136535061_step), globals: FN_353_GLOBALS, callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_0c2cece99049, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_0c2cece99049_step), globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_05f81c45abca, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_05f81c45abca_step), globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_db794a550241, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_db794a550241_step), globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4b2dd8dca56a, step: None, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_50d7c0fc3601, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_50d7c0fc3601_step), globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8b239449cb17, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8b239449cb17_step), globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_15679d9ae2eb, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_15679d9ae2eb_step), globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_00ea4ce7fbc7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_00ea4ce7fbc7_step), globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_074ef4662e60, step: None, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_71b39903fdb5, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_71b39903fdb5_step), globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_eb80becb6a3e, step: None, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_abc352e91bb1, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_abc352e91bb1_step), globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3f4657924eb1, step: None, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_77f2124f5269, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_77f2124f5269_step), globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_94a0c7f4543d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_94a0c7f4543d_step), globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c8fc273ba198, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_c8fc273ba198_step), globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a28d328dfaf9, step: None, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_56b10cadb909, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_56b10cadb909_step), globals: FN_364_GLOBALS, callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_594b4029322d, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_594b4029322d_step), globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_3a465f0580af, step: None, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_21d36baea253, step: None, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_272_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_342_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_1b2a624cff13, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d928797a4e8e, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_d928797a4e8e_step), globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c6c0aaa2f63, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c6c0aaa2f63_step), globals: FN_351_GLOBALS, callees: FN_351_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_cc00b3536ade, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_cc00b3536ade_step), globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_349_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_ad3db50f2e70, step: None, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_344_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_46638e7429c7, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_46638e7429c7_step), globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_049bd892caa0, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_049bd892caa0_step), globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_5918bacd1d4f, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_5918bacd1d4f_step), globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_267_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_2d15de3de222, step: None, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_45d64a467d42, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_7e1ccb1f30e7, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_7e1ccb1f30e7_step), globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_337_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_6e8f899be17d, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_6e8f899be17d_step), globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_01c5f659c8ec, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_01c5f659c8ec_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_33ad680359df, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_33ad680359df_step), globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_caa4e4906a00, step: None, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_b5ec7337746b, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_339_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_a113a5adfb64, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_a113a5adfb64_step), globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_fb76c2a56de7, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_fb76c2a56de7_step), globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_772ccafe6d45, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_772ccafe6d45_step), globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_239_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_fe209c5586cd, step: None, globals: &[], callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2aaeae48a362, step: None, globals: &[], callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_922803e8dfe8, step: None, globals: &[], callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3804ae0acb15, step: None, globals: &[], callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_1be53d8046eb_step), globals: &[], callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b0e7b74973a2, step: None, globals: &[], callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_05e1f60998d4, step: None, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8adec88d2a0e, step: None, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_30e5d26495ad, step: None, globals: &[], callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e0bfecc4511c, step: None, globals: &[], callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae8476b9188b, step: None, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_f8367d1298ab_step), globals: &[], callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c37e22d5ea9, step: None, globals: &[], callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5a859c017e0a, step: None, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_73cf63cf5de4, step: None, globals: &[], callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8efe510c511d, step: None, globals: &[], callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_3b8d50dbc15a_step), globals: &[], callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a7e73fa05f05, step: None, globals: &[], callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d65e45f01956, step: None, globals: &[], callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_8dbf2ea5a938_step), globals: &[], callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_950fab1a0328_step), globals: &[], callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5c06f1814f81, step: None, globals: &[], callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8ba6a77ef47c, step: None, globals: &[], callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_4800249c5b94_step), globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5b9a8ea9dc49, step: None, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f99c33123c2e, step: None, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4f67b78c75ce, step: None, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_59e94571c701, step: None, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_7b2c35be9d49, step: None, globals: &[], callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf4b43924e3c, step: None, globals: &[], callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4307a4f589ee, step: None, globals: &[], callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f335d91e911c, step: None, globals: &[], callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_74a9fa2bfe0a, step: None, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4fbf59feb15f, step: None, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd26bdb27e07, step: None, globals: &[], callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2e4d9f5b106a, step: None, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_cd4bd7b4d705_step), globals: &[], callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_98dff3b8d075, step: None, globals: &[], callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6d4f85b73052, step: None, globals: &[], callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1d9120c955b6, step: None, globals: &[], callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_13515ebcb67a, step: None, globals: &[], callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b877ff870bd7, step: None, globals: &[], callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c98619de64a4, step: None, globals: &[], callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_194959f8417c, step: None, globals: &[], callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_932fef2939d1, step: None, globals: &[], callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_09800fe9ca29, step: None, globals: &[], callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_1bc4d6d542b5_step), globals: &[], callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e807d4f07d67_step), globals: &[], callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_8074c95e219b_step), globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2cb674e6388_step), globals: &[], callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_02663eb4ba1f_step), globals: &[], callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_3d62550f8c7b, step: None, globals: &[], callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_7b2673a6e437, step: None, globals: &[], callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_177e46f9a897, step: None, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9aaed9dd0ad1, step: None, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8f8506d6df3c, step: None, globals: &[], callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_0b8a7b76bb50_step), globals: &[], callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_217b2cbe8b1d, step: None, globals: &[], callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4d14c603695c, step: None, globals: &[], callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_22dd74a6966e, step: None, globals: &[], callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6d5e21194bab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_12089178c6f4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7a89048520b4, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6b201c7793d9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0135d9aa351d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_05275c674cef, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_17e7d6020573, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_ea9d9ce995ad, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d173a6c779a9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_21fc3127218b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_364f639db195, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_425_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_444_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_320_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7a6d79f5bbc3, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_f041ace53af6, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_f041ace53af6_step), globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_b94f9a413ccc, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_b94f9a413ccc_step), globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_921f277f3236, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_921f277f3236_step), globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_446_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c4142c12858a, step: None, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_773624272dd3, step: None, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_439ce0cf6abc, step: None, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e12687a202f2, step: None, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_322_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_244_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2af5eff204bc, step: None, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_a7d19e3810df, step: None, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b7aa7a0cf1a, step: None, globals: &[], callees: FN_91_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_da9198853d18, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8d2498732f32, step: None, globals: &[], callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_aaf21ba5bd8a_step), globals: &[], callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_6b0b72a523bd, step: None, globals: &[], callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_e9d910f2850b, step: None, globals: &[], callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_af70e6f6b98e, step: None, globals: &[], callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2bd2a6484e4c, step: None, globals: &[], callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f05c740771f1, step: None, globals: &[], callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_4479fda59898, step: None, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_16e8bd687259, step: None, globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_7a949cdcc193, step: None, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_e1816a0b43ff, step: None, globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_a26a7ec2a740, step: None, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_30f94ca5a875, step: None, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_89eeccd867ae, step: None, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_1e38cf545298, step: None, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_66022c5204fe, step: None, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_0e679b706bb4, step: None, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_270c166f864b, step: None, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_ff948700b421, step: None, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4e5acc65b5bd, step: Some(ctb_wasm_sub_85899_99792_4::ChunkFns::f_4e5acc65b5bd_step), globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c43c2169583, step: None, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8b523ab475e4, step: None, globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_4be72f191123, step: Some(ctb_wasm_sub_85899_99792_3::ChunkFns::f_4be72f191123_step), globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_862771071373, step: None, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b1d1ef422fb7, step: None, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_438_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1eeea372d6b1, step: None, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a5b67704aaef, step: None, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_66006b659e6a, step: None, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3e24d6682e9c, step: None, globals: &[], callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d138fcd4188e, step: None, globals: &[], callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e496e861a778, step: None, globals: &[], callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0ad35ae415c3, step: None, globals: &[], callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e35c60480e6f, step: None, globals: &[], callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_bf0924e29311_step), globals: &[], callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_0f10e0a30bb9, step: None, globals: &[], callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ae102363b7e9, step: None, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_57f7b3f30fad, step: None, globals: &[], callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_917f968a4d01, step: None, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_afc9c260653b, step: None, globals: &[], callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ecbcd2f7b6b1, step: None, globals: &[], callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f951fcb23ee0, step: None, globals: &[], callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_4c16c9740699, step: None, globals: &[], callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_01311bf54532, step: None, globals: &[], callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_75975c09d77c, step: None, globals: &[], callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_353248f84b3c, step: None, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_97575159cb9b, step: None, globals: &[], callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_68bd8cc4da21, step: None, globals: &[], callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_44d49aea9e48_step), globals: &[], callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_91724bba92b0, step: None, globals: &[], callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd5b93622194, step: None, globals: &[], callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e289185a488c, step: None, globals: &[], callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8784b6b05afe, step: None, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3de003086be6, step: None, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ad3879a41b90, step: None, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ba147d615bd8, step: None, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5ad0ab8754b3, step: None, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_543c475616c9, step: None, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_449070cf0f2f, step: None, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_a2c3b6626074_step), globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_5320bd22e8c8_step), globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5d1809e7ac76, step: None, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b4e42692cbc4, step: None, globals: &[], callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_acad7bf04e18_step), globals: &[], callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_5065397f1541, step: None, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3739361f4d86, step: None, globals: &[], callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8450c6613461, step: None, globals: &[], callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_d665406e3926, step: None, globals: &[], callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_bb49ba0df57a, step: None, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_b1cc4b656df8_step), globals: &[], callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_2a9df8b3e2ab_step), globals: &[], callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_dd89ddbedf64_step), globals: &[], callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_14fe1ffed8a9_step), globals: &[], callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e8d866d5258f, step: None, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_425cd097561c, step: None, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c7a3f49cc1f7_step), globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_75fc823a89d1_step), globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_21e3fee9494e_step), globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_839a490a910a_step), globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c36970612d37, step: None, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_7e2c19972ab1, step: None, globals: &[], callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_84192::ChunkFns::f_5aea1309d491, step: None, globals: &[], callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_02c14a525d55, step: None, globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_2346723b447d, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_30baa171d09b, step: None, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_57f81e354adb, step: None, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_d0d0a3affa11, step: None, globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8d79e79bd052, step: None, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_c6824591d7ae, step: None, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b58a162af706, step: None, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_428_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_8eedf44d32e7, step: None, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b61d7618895a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_b2486a3e1acb, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d5f23a9f3513, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_1_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1905e0e59aa1, step: None, globals: &[], callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_e14aa60924b3, step: None, globals: &[], callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_445_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c280b9f0470b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_9ec93c6443df, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_98c758142853, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e02f22d19586, step: None, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_adfaba4284f9_step), globals: &[], callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_edef68562519, step: None, globals: &[], callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092::ChunkFns::f_73d01ce6c723, step: None, globals: &[], callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1cb2594471c2, step: None, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_9463222754b7_step), globals: &[], callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_440_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_441_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_451_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_3::ChunkFns::f_accaad3881ff, step: None, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_ret_void: BOUND_SIG_P_I32_I32_I32_RET_VOID,
    sig_p_i32_i32_i64_ret_i32: BOUND_SIG_P_I32_I32_I64_RET_I32,
    sig_p_i32_i32_i64_ret_void: BOUND_SIG_P_I32_I32_I64_RET_VOID,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i32_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64,
    sig_p_i32_i64_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_I32_I64_RET_I32,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_RET_I64,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i64_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i32_ret_void: BOUND_SIG_P_I32_RET_VOID,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (2229905u128, [0x97, 0x53, 0x20, 0xfe, 0x42, 0x4f, 0x3a, 0xd6, 0xfc, 0x74, 0xda, 0x39, 0x49, 0x49, 0x57, 0x90, 0xe4, 0x41, 0xc8, 0x0a, 0xa3, 0xc9, 0x3d, 0x5c, 0x62, 0x20, 0xe2, 0x90, 0x0e, 0xf0, 0x51, 0x8c]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590034874",
    accounting_version: 2u32,
    wasm_sha256: [0x78, 0xe1, 0xb0, 0x0e, 0xca, 0x49, 0x44, 0x54, 0xe6, 0x0e, 0x23, 0x0b, 0x7d, 0x19, 0x18, 0x95, 0xb2, 0xce, 0x13, 0x3b, 0x73, 0x32, 0x46, 0x9c, 0xa5, 0xdc, 0xba, 0xc4, 0x89, 0x98, 0x6e, 0x22],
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
    let g25: i32 = 0i32;
    let g26: i32 = 0i32;
    let g27: i32 = 0i32;
    let g28: i32 = 0i32;
    let g29: i32 = 0i32;
    let g30: i32 = 0i32;
    let g31: i32 = 0i32;
    let g32: i32 = 0i32;
    let g33: i32 = 0i32;
    let g34: i32 = 0i32;
    let g35: i32 = 0i32;
    let g36: i32 = 0i32;
    let g37: i32 = 0i32;
    let g38: i32 = 0i32;
    let g39: i32 = 0i32;
    let g40: i32 = 0i32;
    let g41: i32 = 0i32;
    let g42: i32 = 0i32;
    let g43: i32 = 0i32;
    let g44: i32 = 0i32;
    let g45: i32 = 0i32;
    let g46: i32 = 0i32;
    let g47: i32 = 0i32;
    let g48: i32 = 0i32;
    let g49: i32 = 0i32;
    let g50: i32 = 0i32;
    let g51: i32 = 0i32;
    let g52: i32 = 0i32;
    let g53: i32 = 0i32;
    let g54: i32 = 0i32;
    let g55: i32 = 0i32;
    let g56: i32 = 0i32;
    let g57: i32 = 0i32;
    let g58: i32 = 0i32;
    let g59: i32 = 0i32;
    let g60: i32 = 0i32;
    let g61: i32 = 0i32;
    let g62: i32 = 0i32;
    let g63: i32 = 0i32;
    let g64: i32 = 0i32;
    let g65: i32 = 0i32;
    let g66: i32 = 0i32;
    let g67: i32 = 0i32;
    let g68: i32 = 0i32;
    let g69: i32 = 0i32;
    let g70: i32 = 0i32;
    let g71: i32 = 0i32;
    let g72: i32 = 0i32;
    let g73: i32 = 0i32;
    let g74: i32 = 0i32;
    let g75: i32 = 0i32;
    let g76: i32 = 0i32;
    let g77: i32 = 0i32;
    let g78: i32 = 0i32;
    let g79: i32 = 0i32;
    let g80: i32 = 0i32;
    let g81: i32 = 0i32;
    let g82: i32 = 0i32;
    let g83: i32 = 0i32;
    let g84: i32 = 0i32;
    let g85: i32 = 0i32;
    let g86: i32 = 0i32;
    let g87: i32 = 0i32;
    let g88: i32 = 0i32;
    let g89: i32 = 0i32;
    let g90: i32 = 0i32;
    let g91: i32 = 0i32;
    let g92: i32 = 0i32;
    let g93: i32 = 0i32;
    let g94: i32 = 0i32;
    let g95: i32 = 0i32;
    let g96: i32 = 0i32;
    let g97: i32 = 0i32;
    let g98: i32 = 0i32;
    let g99: i32 = 0i32;
    let g100: i32 = 0i32;
    let g101: i32 = 0i32;
    let g102: i32 = 0i32;
    let g103: i32 = 0i32;
    let g104: i32 = 0i32;
    let g105: i32 = 0i32;
    let g106: i32 = 0i32;
    let g107: i32 = 0i32;
    let g108: i32 = 0i32;
    let g109: i32 = 0i32;
    let g110: i32 = 0i32;
    let g111: i32 = 0i32;
    let g112: i32 = 0i32;
    let g113: i32 = 0i32;
    let g114: i32 = 0i32;
    let g115: i32 = 0i32;
    let g116: i32 = 0i32;
    let g117: i32 = 0i32;
    let g118: i32 = 0i32;
    let g119: i32 = 0i32;
    let g120: i32 = 0i32;
    let g121: i32 = 0i32;
    let g122: i32 = 0i32;
    let g123: i32 = 0i32;
    let g124: i32 = 0i32;
    let g125: i32 = 0i32;
    let g126: i32 = 0i32;
    let g127: i32 = 0i32;
    let g128: i32 = 0i32;
    let g129: i32 = 0i32;
    let g130: i32 = 0i32;
    let g131: i32 = 0i32;
    let g132: i32 = 0i32;
    let g133: i32 = 0i32;
    let g134: i32 = 0i32;
    let g135: i32 = 0i32;
    let g136: i32 = 0i32;
    let g137: i32 = 0i32;
    let g138: i32 = 0i32;
    let g139: i32 = 0i32;
    let g140: i32 = 0i32;
    let g141: i32 = 0i32;
    let g142: i32 = 0i32;
    let g143: i32 = 0i32;
    let g144: i32 = 0i32;
    let g145: i32 = 0i32;
    let g146: i32 = 0i32;
    let g147: i32 = 0i32;
    let g148: i32 = 0i32;
    let g149: i32 = 0i32;
    let g150: i32 = 0i32;
    let g151: i32 = 0i32;
    let g152: i32 = 0i32;
    let g153: i32 = 0i32;
    let g154: i32 = 0i32;
    let g155: i32 = 0i32;
    let g156: i32 = 0i32;
    let g157: i32 = 0i32;
    let g158: i32 = 0i32;
    let g159: i32 = 0i32;
    let g160: i32 = 0i32;
    let g161: i32 = 0i32;
    let g162: i32 = 0i32;
    let g163: i32 = 0i32;
    let g164: i32 = 0i32;
    let g165: i32 = 0i32;
    let g166: i32 = 0i32;
    let g167: i32 = 0i32;
    let g168: i32 = 0i32;
    let g169: i32 = 0i32;
    let g170: i32 = 0i32;
    let g171: i32 = 0i32;
    let g172: i32 = 0i32;
    let g173: i32 = 0i32;
    let g174: i32 = 0i32;
    let g175: i32 = 0i32;
    let g176: i32 = 0i32;
    let g177: i32 = 0i32;
    let g178: i32 = 0i32;
    let g179: i32 = 0i32;
    let g180: i32 = 0i32;
    let g181: i32 = 0i32;
    let g182: i32 = 0i32;
    let g183: i32 = 0i32;
    let g184: i32 = 0i32;
    let g185: i32 = 0i32;
    let g186: i32 = 0i32;
    let g187: i32 = 0i32;
    let g188: i32 = 0i32;
    let g189: i32 = 0i32;
    let g190: i32 = 0i32;
    let g191: i32 = 0i32;
    let g192: i32 = 0i32;
    let g193: i32 = 0i32;
    let g194: i32 = 0i32;
    let g195: i32 = 0i32;
    let g196: i32 = 0i32;
    let g197: i32 = 0i32;
    let g198: i32 = 0i32;
    let g199: i32 = 0i32;
    let g200: i32 = 0i32;
    let g201: i32 = 0i32;
    let g202: i32 = 0i32;
    let g203: i32 = 0i32;
    let g204: i32 = 0i32;
    let g205: i32 = 0i32;
    let g206: i32 = 0i32;
    let g207: i32 = 0i32;
    let g208: i32 = 0i32;
    let g209: i32 = 0i32;
    let g210: i32 = 0i32;
    let g211: i32 = 0i32;
    let g212: i32 = 0i32;
    let g213: i32 = 0i32;
    let g214: i32 = 0i32;
    let g215: i32 = 0i32;
    let g216: i32 = 0i32;
    let g217: i32 = 0i32;
    let g218: i32 = 0i32;
    let g219: i32 = 0i32;
    let g220: i32 = 0i32;
    let g221: i32 = 0i32;
    let g222: i32 = 0i32;
    let g223: i32 = 0i32;
    let g224: i32 = 0i32;
    let g225: i32 = 0i32;
    let g226: i32 = 0i32;
    let g227: i32 = 0i32;
    let g228: i32 = 0i32;
    let g229: i32 = 0i32;
    let g230: i32 = 0i32;
    let g231: i32 = 0i32;
    let g232: i32 = 0i32;
    let g233: i32 = 0i32;
    let g234: i32 = 0i32;
    let g235: i32 = 0i32;
    let g236: i32 = 0i32;
    let g237: i32 = 0i32;
    let g238: i32 = 0i32;
    let g239: i32 = 0i32;
    let g240: i32 = 0i32;
    let g241: i32 = 0i32;
    let g242: i32 = 0i32;
    let g243: i32 = 0i32;
    let g244: i32 = 0i32;
    let g245: i32 = 0i32;
    let g246: i32 = 0i32;
    let g247: i32 = 0i32;
    let g248: i32 = 0i32;
    let g249: i32 = 0i32;
    let g250: i32 = 0i32;
    let g251: i32 = 0i32;
    let g252: i32 = 0i32;
    let g253: i32 = 0i32;
    let g254: i32 = 0i32;
    let g255: i32 = 0i32;
    let g256: i32 = 0i32;
    let g257: i32 = 0i32;
    let g258: i32 = 0i32;
    let g259: i32 = 0i32;
    let g260: i32 = 0i32;
    let g261: i32 = 0i32;
    let g262: i32 = 0i32;
    let g263: i32 = 0i32;
    let g264: i32 = 0i32;
    let g265: i32 = 0i32;
    let g266: i32 = 0i32;
    let g267: i32 = 0i32;
    let g268: i32 = 0i32;
    let g269: i32 = 0i32;
    let g270: i32 = 0i32;
    let g271: i32 = 0i32;
    let g272: i32 = 0i32;
    let g273: i32 = 0i32;
    let g274: i32 = 0i32;
    let g275: i32 = 0i32;
    let g276: i32 = 0i32;
    let g277: i32 = 0i32;
    let g278: i32 = 0i32;
    let g279: i32 = 0i32;
    let g280: i32 = 0i32;
    let g281: i32 = 0i32;
    let g282: i32 = 0i32;
    let g283: i32 = 0i32;
    let g284: i32 = 0i32;
    let g285: i32 = 0i32;
    let g286: i32 = 0i32;
    let g287: i32 = 0i32;
    let g288: i32 = 0i32;
    let g289: i32 = 0i32;
    let g290: i32 = 0i32;
    let g291: i32 = 0i32;
    let g292: i32 = 0i32;
    let g293: i32 = 0i32;
    let g294: i32 = 0i32;
    let g295: i32 = 0i32;
    let g296: i32 = 0i32;
    let g297: i32 = 0i32;
    let g298: i32 = 0i32;
    let g299: i32 = 0i32;
    let g300: i32 = 0i32;
    let g301: i32 = 0i32;
    let g302: i32 = 0i32;
    let g303: i32 = 0i32;
    let g304: i32 = 0i32;
    let g305: i32 = 0i32;
    let g306: i32 = 0i32;
    let g307: i32 = 0i32;
    let g308: i32 = 0i32;
    let g309: i32 = 0i32;
    let g310: i32 = 0i32;
    let g311: i32 = 0i32;
    let g312: i32 = 0i32;
    let g313: i32 = 0i32;
    let g314: i32 = 0i32;
    let g315: i32 = 0i32;
    let g316: i32 = 0i32;
    let g317: i32 = 0i32;
    let g318: i32 = 0i32;
    let g319: i32 = 0i32;
    let g320: i32 = 0i32;
    let g321: i32 = 0i32;
    let g322: i32 = 0i32;
    let g323: i32 = 0i32;
    let g324: i32 = 0i32;
    let g325: i32 = 0i32;
    let g326: i32 = 0i32;
    let g327: i32 = 0i32;
    let g328: i32 = 0i32;
    let g329: i32 = 0i32;
    let g330: i32 = 0i32;
    let g331: i32 = 0i32;
    let g332: i32 = 0i32;
    let g333: i32 = 0i32;
    let g334: i32 = 0i32;
    let g335: i32 = 0i32;
    let g336: i32 = 0i32;
    let g337: i32 = 0i32;
    let g338: i32 = 0i32;
    let g339: i32 = 0i32;
    let g340: i32 = 0i32;
    let g341: i32 = 0i32;
    let g342: i32 = 0i32;
    let g343: i32 = 0i32;
    let g344: i32 = 0i32;
    let g345: i32 = 0i32;
    let g346: i32 = 0i32;
    let g347: i32 = 0i32;
    let g348: i32 = 0i32;
    let g349: i32 = 0i32;
    let g350: i32 = 0i32;
    let g351: i32 = 0i32;
    let g352: i32 = 0i32;
    let g353: i32 = 0i32;
    let g354: i32 = 0i32;
    let g355: i32 = 0i32;
    let g356: i32 = 0i32;
    let g357: i32 = 0i32;
    let g358: i32 = 0i32;
    let g359: i32 = 0i32;
    let g360: i32 = 0i32;
    let g361: i32 = 0i32;
    let g362: i32 = 0i32;
    let g363: i32 = 0i32;
    let g364: i32 = 0i32;
    let g365: i32 = 0i32;
    let g366: i32 = 0i32;
    let g367: i32 = 0i32;
    let g368: i32 = 0i32;
    let g369: i32 = 0i32;
    let g370: i32 = 0i32;
    let g371: i32 = 0i32;
    let g372: i32 = 0i32;
    let g373: i32 = 0i32;
    let g374: i32 = 0i32;
    let g375: i32 = 0i32;
    let g376: i32 = 0i32;
    let g377: i32 = 0i32;
    let g378: i32 = 0i32;
    let g379: i32 = 0i32;
    let g380: i32 = 256i32;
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
    vm.heap_ptr = g380;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39, g40, g41, g42, g43, g44, g45, g46, g47, g48, g49, g50, g51, g52, g53, g54, g55, g56, g57, g58, g59, g60, g61, g62, g63, g64, g65, g66, g67, g68, g69, g70, g71, g72, g73, g74, g75, g76, g77, g78, g79, g80, g81, g82, g83, g84, g85, g86, g87, g88, g89, g90, g91, g92, g93, g94, g95, g96, g97, g98, g99, g100, g101, g102, g103, g104, g105, g106, g107, g108, g109, g110, g111, g112, g113, g114, g115, g116, g117, g118, g119, g120, g121, g122, g123, g124, g125, g126, g127, g128, g129, g130, g131, g132, g133, g134, g135, g136, g137, g138, g139, g140, g141, g142, g143, g144, g145, g146, g147, g148, g149, g150, g151, g152, g153, g154, g155, g156, g157, g158, g159, g160, g161, g162, g163, g164, g165, g166, g167, g168, g169, g170, g171, g172, g173, g174, g175, g176, g177, g178, g179, g180, g181, g182, g183, g184, g185, g186, g187, g188, g189, g190, g191, g192, g193, g194, g195, g196, g197, g198, g199, g200, g201, g202, g203, g204, g205, g206, g207, g208, g209, g210, g211, g212, g213, g214, g215, g216, g217, g218, g219, g220, g221, g222, g223, g224, g225, g226, g227, g228, g229, g230, g231, g232, g233, g234, g235, g236, g237, g238, g239, g240, g241, g242, g243, g244, g245, g246, g247, g248, g249, g250, g251, g252, g253, g254, g255, g256, g257, g258, g259, g260, g261, g262, g263, g264, g265, g266, g267, g268, g269, g270, g271, g272, g273, g274, g275, g276, g277, g278, g279, g280, g281, g282, g283, g284, g285, g286, g287, g288, g289, g290, g291, g292, g293, g294, g295, g296, g297, g298, g299, g300, g301, g302, g303, g304, g305, g306, g307, g308, g309, g310, g311, g312, g313, g314, g315, g316, g317, g318, g319, g320, g321, g322, g323, g324, g325, g326, g327, g328, g329, g330, g331, g332, g333, g334, g335, g336, g337, g338, g339, g340, g341, g342, g343, g344, g345, g346, g347, g348, g349, g350, g351, g352, g353, g354, g355, g356, g357, g358, g359, g360, g361, g362, g363, g364, g365, g366, g367, g368, g369, g370, g371, g372, g373, g374, g375, g376, g377, g378, g379];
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
            "__sl_inited" => self.vm.globals_i32.get(0usize).copied(),
            "__c_0" => self.vm.globals_i32.get(1usize).copied(),
            "__c_1" => self.vm.globals_i32.get(2usize).copied(),
            "__c_2" => self.vm.globals_i32.get(3usize).copied(),
            "__c_3" => self.vm.globals_i32.get(4usize).copied(),
            "__c_4" => self.vm.globals_i32.get(5usize).copied(),
            "__c_5" => self.vm.globals_i32.get(6usize).copied(),
            "__c_6" => self.vm.globals_i32.get(7usize).copied(),
            "__c_7" => self.vm.globals_i32.get(8usize).copied(),
            "__c_8" => self.vm.globals_i32.get(9usize).copied(),
            "__c_9" => self.vm.globals_i32.get(10usize).copied(),
            "__c_10" => self.vm.globals_i32.get(11usize).copied(),
            "__c_11" => self.vm.globals_i32.get(12usize).copied(),
            "__c_12" => self.vm.globals_i32.get(13usize).copied(),
            "__c_13" => self.vm.globals_i32.get(14usize).copied(),
            "__c_14" => self.vm.globals_i32.get(15usize).copied(),
            "__c_15" => self.vm.globals_i32.get(16usize).copied(),
            "__c_16" => self.vm.globals_i32.get(17usize).copied(),
            "__c_17" => self.vm.globals_i32.get(18usize).copied(),
            "__c_18" => self.vm.globals_i32.get(19usize).copied(),
            "__c_19" => self.vm.globals_i32.get(20usize).copied(),
            "__c_20" => self.vm.globals_i32.get(21usize).copied(),
            "__c_21" => self.vm.globals_i32.get(22usize).copied(),
            "__c_22" => self.vm.globals_i32.get(23usize).copied(),
            "__c_23" => self.vm.globals_i32.get(24usize).copied(),
            "__c_24" => self.vm.globals_i32.get(25usize).copied(),
            "__c_25" => self.vm.globals_i32.get(26usize).copied(),
            "__c_26" => self.vm.globals_i32.get(27usize).copied(),
            "__c_27" => self.vm.globals_i32.get(28usize).copied(),
            "__c_28" => self.vm.globals_i32.get(29usize).copied(),
            "__c_29" => self.vm.globals_i32.get(30usize).copied(),
            "__c_30" => self.vm.globals_i32.get(31usize).copied(),
            "__c_31" => self.vm.globals_i32.get(32usize).copied(),
            "__c_32" => self.vm.globals_i32.get(33usize).copied(),
            "__c_33" => self.vm.globals_i32.get(34usize).copied(),
            "__c_34" => self.vm.globals_i32.get(35usize).copied(),
            "__c_35" => self.vm.globals_i32.get(36usize).copied(),
            "__c_36" => self.vm.globals_i32.get(37usize).copied(),
            "__c_37" => self.vm.globals_i32.get(38usize).copied(),
            "__c_38" => self.vm.globals_i32.get(39usize).copied(),
            "__c_39" => self.vm.globals_i32.get(40usize).copied(),
            "__c_40" => self.vm.globals_i32.get(41usize).copied(),
            "__c_41" => self.vm.globals_i32.get(42usize).copied(),
            "__c_42" => self.vm.globals_i32.get(43usize).copied(),
            "__c_43" => self.vm.globals_i32.get(44usize).copied(),
            "__c_44" => self.vm.globals_i32.get(45usize).copied(),
            "__c_45" => self.vm.globals_i32.get(46usize).copied(),
            "__c_46" => self.vm.globals_i32.get(47usize).copied(),
            "__c_47" => self.vm.globals_i32.get(48usize).copied(),
            "__c_48" => self.vm.globals_i32.get(49usize).copied(),
            "__c_49" => self.vm.globals_i32.get(50usize).copied(),
            "__c_50" => self.vm.globals_i32.get(51usize).copied(),
            "__c_51" => self.vm.globals_i32.get(52usize).copied(),
            "__c_52" => self.vm.globals_i32.get(53usize).copied(),
            "__c_53" => self.vm.globals_i32.get(54usize).copied(),
            "__c_54" => self.vm.globals_i32.get(55usize).copied(),
            "__c_55" => self.vm.globals_i32.get(56usize).copied(),
            "__c_56" => self.vm.globals_i32.get(57usize).copied(),
            "__c_57" => self.vm.globals_i32.get(58usize).copied(),
            "__c_58" => self.vm.globals_i32.get(59usize).copied(),
            "__c_59" => self.vm.globals_i32.get(60usize).copied(),
            "__c_60" => self.vm.globals_i32.get(61usize).copied(),
            "__c_61" => self.vm.globals_i32.get(62usize).copied(),
            "__c_62" => self.vm.globals_i32.get(63usize).copied(),
            "__c_63" => self.vm.globals_i32.get(64usize).copied(),
            "__c_64" => self.vm.globals_i32.get(65usize).copied(),
            "__c_65" => self.vm.globals_i32.get(66usize).copied(),
            "__c_66" => self.vm.globals_i32.get(67usize).copied(),
            "__c_67" => self.vm.globals_i32.get(68usize).copied(),
            "__c_68" => self.vm.globals_i32.get(69usize).copied(),
            "__c_69" => self.vm.globals_i32.get(70usize).copied(),
            "__c_70" => self.vm.globals_i32.get(71usize).copied(),
            "__c_71" => self.vm.globals_i32.get(72usize).copied(),
            "__c_72" => self.vm.globals_i32.get(73usize).copied(),
            "__c_73" => self.vm.globals_i32.get(74usize).copied(),
            "__c_74" => self.vm.globals_i32.get(75usize).copied(),
            "__c_75" => self.vm.globals_i32.get(76usize).copied(),
            "__c_76" => self.vm.globals_i32.get(77usize).copied(),
            "__c_77" => self.vm.globals_i32.get(78usize).copied(),
            "__c_78" => self.vm.globals_i32.get(79usize).copied(),
            "__c_79" => self.vm.globals_i32.get(80usize).copied(),
            "__c_80" => self.vm.globals_i32.get(81usize).copied(),
            "__c_81" => self.vm.globals_i32.get(82usize).copied(),
            "__c_82" => self.vm.globals_i32.get(83usize).copied(),
            "__c_83" => self.vm.globals_i32.get(84usize).copied(),
            "__c_84" => self.vm.globals_i32.get(85usize).copied(),
            "__c_85" => self.vm.globals_i32.get(86usize).copied(),
            "__c_86" => self.vm.globals_i32.get(87usize).copied(),
            "__c_87" => self.vm.globals_i32.get(88usize).copied(),
            "__c_88" => self.vm.globals_i32.get(89usize).copied(),
            "__c_89" => self.vm.globals_i32.get(90usize).copied(),
            "__c_90" => self.vm.globals_i32.get(91usize).copied(),
            "__c_91" => self.vm.globals_i32.get(92usize).copied(),
            "__c_92" => self.vm.globals_i32.get(93usize).copied(),
            "__c_93" => self.vm.globals_i32.get(94usize).copied(),
            "__c_94" => self.vm.globals_i32.get(95usize).copied(),
            "__c_95" => self.vm.globals_i32.get(96usize).copied(),
            "__c_96" => self.vm.globals_i32.get(97usize).copied(),
            "__c_97" => self.vm.globals_i32.get(98usize).copied(),
            "__c_98" => self.vm.globals_i32.get(99usize).copied(),
            "__c_99" => self.vm.globals_i32.get(100usize).copied(),
            "__c_100" => self.vm.globals_i32.get(101usize).copied(),
            "__c_101" => self.vm.globals_i32.get(102usize).copied(),
            "__c_102" => self.vm.globals_i32.get(103usize).copied(),
            "__c_103" => self.vm.globals_i32.get(104usize).copied(),
            "__c_104" => self.vm.globals_i32.get(105usize).copied(),
            "__c_105" => self.vm.globals_i32.get(106usize).copied(),
            "__c_106" => self.vm.globals_i32.get(107usize).copied(),
            "__c_107" => self.vm.globals_i32.get(108usize).copied(),
            "__c_108" => self.vm.globals_i32.get(109usize).copied(),
            "__c_109" => self.vm.globals_i32.get(110usize).copied(),
            "__c_110" => self.vm.globals_i32.get(111usize).copied(),
            "__c_111" => self.vm.globals_i32.get(112usize).copied(),
            "__c_112" => self.vm.globals_i32.get(113usize).copied(),
            "__c_113" => self.vm.globals_i32.get(114usize).copied(),
            "__c_114" => self.vm.globals_i32.get(115usize).copied(),
            "__c_115" => self.vm.globals_i32.get(116usize).copied(),
            "__c_116" => self.vm.globals_i32.get(117usize).copied(),
            "__c_117" => self.vm.globals_i32.get(118usize).copied(),
            "__c_118" => self.vm.globals_i32.get(119usize).copied(),
            "__c_119" => self.vm.globals_i32.get(120usize).copied(),
            "__c_120" => self.vm.globals_i32.get(121usize).copied(),
            "__c_121" => self.vm.globals_i32.get(122usize).copied(),
            "__c_122" => self.vm.globals_i32.get(123usize).copied(),
            "__c_123" => self.vm.globals_i32.get(124usize).copied(),
            "__c_124" => self.vm.globals_i32.get(125usize).copied(),
            "__c_125" => self.vm.globals_i32.get(126usize).copied(),
            "__c_126" => self.vm.globals_i32.get(127usize).copied(),
            "__c_127" => self.vm.globals_i32.get(128usize).copied(),
            "__c_128" => self.vm.globals_i32.get(129usize).copied(),
            "__c_129" => self.vm.globals_i32.get(130usize).copied(),
            "__c_130" => self.vm.globals_i32.get(131usize).copied(),
            "__c_131" => self.vm.globals_i32.get(132usize).copied(),
            "__c_132" => self.vm.globals_i32.get(133usize).copied(),
            "__c_133" => self.vm.globals_i32.get(134usize).copied(),
            "__c_134" => self.vm.globals_i32.get(135usize).copied(),
            "__c_135" => self.vm.globals_i32.get(136usize).copied(),
            "__c_136" => self.vm.globals_i32.get(137usize).copied(),
            "__c_137" => self.vm.globals_i32.get(138usize).copied(),
            "__c_138" => self.vm.globals_i32.get(139usize).copied(),
            "__c_139" => self.vm.globals_i32.get(140usize).copied(),
            "__c_140" => self.vm.globals_i32.get(141usize).copied(),
            "__c_141" => self.vm.globals_i32.get(142usize).copied(),
            "__c_142" => self.vm.globals_i32.get(143usize).copied(),
            "__c_143" => self.vm.globals_i32.get(144usize).copied(),
            "__c_144" => self.vm.globals_i32.get(145usize).copied(),
            "__c_145" => self.vm.globals_i32.get(146usize).copied(),
            "__c_146" => self.vm.globals_i32.get(147usize).copied(),
            "__c_147" => self.vm.globals_i32.get(148usize).copied(),
            "__c_148" => self.vm.globals_i32.get(149usize).copied(),
            "__c_149" => self.vm.globals_i32.get(150usize).copied(),
            "__c_150" => self.vm.globals_i32.get(151usize).copied(),
            "__c_151" => self.vm.globals_i32.get(152usize).copied(),
            "__c_152" => self.vm.globals_i32.get(153usize).copied(),
            "__c_153" => self.vm.globals_i32.get(154usize).copied(),
            "__c_154" => self.vm.globals_i32.get(155usize).copied(),
            "__c_155" => self.vm.globals_i32.get(156usize).copied(),
            "__c_156" => self.vm.globals_i32.get(157usize).copied(),
            "__c_157" => self.vm.globals_i32.get(158usize).copied(),
            "__c_158" => self.vm.globals_i32.get(159usize).copied(),
            "__c_159" => self.vm.globals_i32.get(160usize).copied(),
            "__c_160" => self.vm.globals_i32.get(161usize).copied(),
            "__c_161" => self.vm.globals_i32.get(162usize).copied(),
            "__c_162" => self.vm.globals_i32.get(163usize).copied(),
            "__c_163" => self.vm.globals_i32.get(164usize).copied(),
            "__c_164" => self.vm.globals_i32.get(165usize).copied(),
            "__c_165" => self.vm.globals_i32.get(166usize).copied(),
            "__c_166" => self.vm.globals_i32.get(167usize).copied(),
            "__c_167" => self.vm.globals_i32.get(168usize).copied(),
            "__c_168" => self.vm.globals_i32.get(169usize).copied(),
            "__c_169" => self.vm.globals_i32.get(170usize).copied(),
            "__c_170" => self.vm.globals_i32.get(171usize).copied(),
            "__c_171" => self.vm.globals_i32.get(172usize).copied(),
            "__c_172" => self.vm.globals_i32.get(173usize).copied(),
            "__c_173" => self.vm.globals_i32.get(174usize).copied(),
            "__c_174" => self.vm.globals_i32.get(175usize).copied(),
            "__c_175" => self.vm.globals_i32.get(176usize).copied(),
            "__c_176" => self.vm.globals_i32.get(177usize).copied(),
            "__c_177" => self.vm.globals_i32.get(178usize).copied(),
            "__c_178" => self.vm.globals_i32.get(179usize).copied(),
            "__c_179" => self.vm.globals_i32.get(180usize).copied(),
            "__c_180" => self.vm.globals_i32.get(181usize).copied(),
            "__c_181" => self.vm.globals_i32.get(182usize).copied(),
            "__c_182" => self.vm.globals_i32.get(183usize).copied(),
            "__c_183" => self.vm.globals_i32.get(184usize).copied(),
            "__c_184" => self.vm.globals_i32.get(185usize).copied(),
            "__c_185" => self.vm.globals_i32.get(186usize).copied(),
            "__c_186" => self.vm.globals_i32.get(187usize).copied(),
            "__c_187" => self.vm.globals_i32.get(188usize).copied(),
            "__c_188" => self.vm.globals_i32.get(189usize).copied(),
            "__c_189" => self.vm.globals_i32.get(190usize).copied(),
            "__c_190" => self.vm.globals_i32.get(191usize).copied(),
            "__c_191" => self.vm.globals_i32.get(192usize).copied(),
            "__c_192" => self.vm.globals_i32.get(193usize).copied(),
            "__c_193" => self.vm.globals_i32.get(194usize).copied(),
            "__c_194" => self.vm.globals_i32.get(195usize).copied(),
            "__c_195" => self.vm.globals_i32.get(196usize).copied(),
            "__c_196" => self.vm.globals_i32.get(197usize).copied(),
            "__c_197" => self.vm.globals_i32.get(198usize).copied(),
            "__c_198" => self.vm.globals_i32.get(199usize).copied(),
            "__c_199" => self.vm.globals_i32.get(200usize).copied(),
            "__c_200" => self.vm.globals_i32.get(201usize).copied(),
            "__c_201" => self.vm.globals_i32.get(202usize).copied(),
            "__c_202" => self.vm.globals_i32.get(203usize).copied(),
            "__c_203" => self.vm.globals_i32.get(204usize).copied(),
            "__c_204" => self.vm.globals_i32.get(205usize).copied(),
            "__c_205" => self.vm.globals_i32.get(206usize).copied(),
            "__c_206" => self.vm.globals_i32.get(207usize).copied(),
            "__c_207" => self.vm.globals_i32.get(208usize).copied(),
            "__c_208" => self.vm.globals_i32.get(209usize).copied(),
            "__c_209" => self.vm.globals_i32.get(210usize).copied(),
            "__c_210" => self.vm.globals_i32.get(211usize).copied(),
            "__c_211" => self.vm.globals_i32.get(212usize).copied(),
            "__c_212" => self.vm.globals_i32.get(213usize).copied(),
            "__c_213" => self.vm.globals_i32.get(214usize).copied(),
            "__c_214" => self.vm.globals_i32.get(215usize).copied(),
            "__c_215" => self.vm.globals_i32.get(216usize).copied(),
            "__c_216" => self.vm.globals_i32.get(217usize).copied(),
            "__c_217" => self.vm.globals_i32.get(218usize).copied(),
            "__c_218" => self.vm.globals_i32.get(219usize).copied(),
            "__c_219" => self.vm.globals_i32.get(220usize).copied(),
            "__c_220" => self.vm.globals_i32.get(221usize).copied(),
            "__c_221" => self.vm.globals_i32.get(222usize).copied(),
            "__c_222" => self.vm.globals_i32.get(223usize).copied(),
            "__c_223" => self.vm.globals_i32.get(224usize).copied(),
            "__c_224" => self.vm.globals_i32.get(225usize).copied(),
            "__c_225" => self.vm.globals_i32.get(226usize).copied(),
            "__c_226" => self.vm.globals_i32.get(227usize).copied(),
            "__c_227" => self.vm.globals_i32.get(228usize).copied(),
            "__c_228" => self.vm.globals_i32.get(229usize).copied(),
            "__c_229" => self.vm.globals_i32.get(230usize).copied(),
            "__c_230" => self.vm.globals_i32.get(231usize).copied(),
            "__c_231" => self.vm.globals_i32.get(232usize).copied(),
            "__c_232" => self.vm.globals_i32.get(233usize).copied(),
            "__c_233" => self.vm.globals_i32.get(234usize).copied(),
            "__c_234" => self.vm.globals_i32.get(235usize).copied(),
            "__c_235" => self.vm.globals_i32.get(236usize).copied(),
            "__c_236" => self.vm.globals_i32.get(237usize).copied(),
            "__c_237" => self.vm.globals_i32.get(238usize).copied(),
            "__c_238" => self.vm.globals_i32.get(239usize).copied(),
            "__c_239" => self.vm.globals_i32.get(240usize).copied(),
            "__c_240" => self.vm.globals_i32.get(241usize).copied(),
            "__c_241" => self.vm.globals_i32.get(242usize).copied(),
            "__c_242" => self.vm.globals_i32.get(243usize).copied(),
            "__c_243" => self.vm.globals_i32.get(244usize).copied(),
            "__c_244" => self.vm.globals_i32.get(245usize).copied(),
            "__c_245" => self.vm.globals_i32.get(246usize).copied(),
            "__c_246" => self.vm.globals_i32.get(247usize).copied(),
            "__c_247" => self.vm.globals_i32.get(248usize).copied(),
            "__c_248" => self.vm.globals_i32.get(249usize).copied(),
            "__c_249" => self.vm.globals_i32.get(250usize).copied(),
            "__c_250" => self.vm.globals_i32.get(251usize).copied(),
            "__c_251" => self.vm.globals_i32.get(252usize).copied(),
            "__c_252" => self.vm.globals_i32.get(253usize).copied(),
            "__c_253" => self.vm.globals_i32.get(254usize).copied(),
            "__c_254" => self.vm.globals_i32.get(255usize).copied(),
            "__c_255" => self.vm.globals_i32.get(256usize).copied(),
            "__c_256" => self.vm.globals_i32.get(257usize).copied(),
            "__c_257" => self.vm.globals_i32.get(258usize).copied(),
            "__c_258" => self.vm.globals_i32.get(259usize).copied(),
            "__c_259" => self.vm.globals_i32.get(260usize).copied(),
            "__c_260" => self.vm.globals_i32.get(261usize).copied(),
            "__c_261" => self.vm.globals_i32.get(262usize).copied(),
            "__c_262" => self.vm.globals_i32.get(263usize).copied(),
            "__c_263" => self.vm.globals_i32.get(264usize).copied(),
            "__c_264" => self.vm.globals_i32.get(265usize).copied(),
            "__c_265" => self.vm.globals_i32.get(266usize).copied(),
            "__c_266" => self.vm.globals_i32.get(267usize).copied(),
            "__c_267" => self.vm.globals_i32.get(268usize).copied(),
            "__c_268" => self.vm.globals_i32.get(269usize).copied(),
            "__c_269" => self.vm.globals_i32.get(270usize).copied(),
            "__c_270" => self.vm.globals_i32.get(271usize).copied(),
            "__c_271" => self.vm.globals_i32.get(272usize).copied(),
            "__c_272" => self.vm.globals_i32.get(273usize).copied(),
            "__c_273" => self.vm.globals_i32.get(274usize).copied(),
            "__c_274" => self.vm.globals_i32.get(275usize).copied(),
            "__c_275" => self.vm.globals_i32.get(276usize).copied(),
            "__c_276" => self.vm.globals_i32.get(277usize).copied(),
            "__c_277" => self.vm.globals_i32.get(278usize).copied(),
            "__c_278" => self.vm.globals_i32.get(279usize).copied(),
            "__c_279" => self.vm.globals_i32.get(280usize).copied(),
            "__c_280" => self.vm.globals_i32.get(281usize).copied(),
            "__c_281" => self.vm.globals_i32.get(282usize).copied(),
            "__c_282" => self.vm.globals_i32.get(283usize).copied(),
            "__c_283" => self.vm.globals_i32.get(284usize).copied(),
            "__c_284" => self.vm.globals_i32.get(285usize).copied(),
            "__c_285" => self.vm.globals_i32.get(286usize).copied(),
            "__c_286" => self.vm.globals_i32.get(287usize).copied(),
            "__c_287" => self.vm.globals_i32.get(288usize).copied(),
            "__c_288" => self.vm.globals_i32.get(289usize).copied(),
            "__c_289" => self.vm.globals_i32.get(290usize).copied(),
            "__c_290" => self.vm.globals_i32.get(291usize).copied(),
            "__c_291" => self.vm.globals_i32.get(292usize).copied(),
            "__c_292" => self.vm.globals_i32.get(293usize).copied(),
            "__c_293" => self.vm.globals_i32.get(294usize).copied(),
            "__c_294" => self.vm.globals_i32.get(295usize).copied(),
            "__c_295" => self.vm.globals_i32.get(296usize).copied(),
            "__c_296" => self.vm.globals_i32.get(297usize).copied(),
            "__c_297" => self.vm.globals_i32.get(298usize).copied(),
            "__c_298" => self.vm.globals_i32.get(299usize).copied(),
            "__c_299" => self.vm.globals_i32.get(300usize).copied(),
            "__c_300" => self.vm.globals_i32.get(301usize).copied(),
            "__c_301" => self.vm.globals_i32.get(302usize).copied(),
            "__c_302" => self.vm.globals_i32.get(303usize).copied(),
            "__c_303" => self.vm.globals_i32.get(304usize).copied(),
            "__c_304" => self.vm.globals_i32.get(305usize).copied(),
            "__c_305" => self.vm.globals_i32.get(306usize).copied(),
            "__c_306" => self.vm.globals_i32.get(307usize).copied(),
            "__c_307" => self.vm.globals_i32.get(308usize).copied(),
            "__c_308" => self.vm.globals_i32.get(309usize).copied(),
            "__c_309" => self.vm.globals_i32.get(310usize).copied(),
            "__c_310" => self.vm.globals_i32.get(311usize).copied(),
            "__c_311" => self.vm.globals_i32.get(312usize).copied(),
            "__c_312" => self.vm.globals_i32.get(313usize).copied(),
            "__c_313" => self.vm.globals_i32.get(314usize).copied(),
            "__c_314" => self.vm.globals_i32.get(315usize).copied(),
            "__c_315" => self.vm.globals_i32.get(316usize).copied(),
            "__c_316" => self.vm.globals_i32.get(317usize).copied(),
            "__c_317" => self.vm.globals_i32.get(318usize).copied(),
            "__c_318" => self.vm.globals_i32.get(319usize).copied(),
            "__c_319" => self.vm.globals_i32.get(320usize).copied(),
            "__c_320" => self.vm.globals_i32.get(321usize).copied(),
            "__c_321" => self.vm.globals_i32.get(322usize).copied(),
            "__c_322" => self.vm.globals_i32.get(323usize).copied(),
            "__c_323" => self.vm.globals_i32.get(324usize).copied(),
            "__c_324" => self.vm.globals_i32.get(325usize).copied(),
            "__c_325" => self.vm.globals_i32.get(326usize).copied(),
            "__c_326" => self.vm.globals_i32.get(327usize).copied(),
            "__c_327" => self.vm.globals_i32.get(328usize).copied(),
            "__c_328" => self.vm.globals_i32.get(329usize).copied(),
            "__c_329" => self.vm.globals_i32.get(330usize).copied(),
            "__c_330" => self.vm.globals_i32.get(331usize).copied(),
            "__c_331" => self.vm.globals_i32.get(332usize).copied(),
            "__c_332" => self.vm.globals_i32.get(333usize).copied(),
            "__c_333" => self.vm.globals_i32.get(334usize).copied(),
            "__c_334" => self.vm.globals_i32.get(335usize).copied(),
            "__c_335" => self.vm.globals_i32.get(336usize).copied(),
            "__c_336" => self.vm.globals_i32.get(337usize).copied(),
            "__c_337" => self.vm.globals_i32.get(338usize).copied(),
            "__c_338" => self.vm.globals_i32.get(339usize).copied(),
            "__c_339" => self.vm.globals_i32.get(340usize).copied(),
            "__c_340" => self.vm.globals_i32.get(341usize).copied(),
            "__c_341" => self.vm.globals_i32.get(342usize).copied(),
            "__c_342" => self.vm.globals_i32.get(343usize).copied(),
            "__c_343" => self.vm.globals_i32.get(344usize).copied(),
            "__c_344" => self.vm.globals_i32.get(345usize).copied(),
            "__c_345" => self.vm.globals_i32.get(346usize).copied(),
            "__c_346" => self.vm.globals_i32.get(347usize).copied(),
            "__c_347" => self.vm.globals_i32.get(348usize).copied(),
            "__c_348" => self.vm.globals_i32.get(349usize).copied(),
            "__c_349" => self.vm.globals_i32.get(350usize).copied(),
            "__c_350" => self.vm.globals_i32.get(351usize).copied(),
            "__c_351" => self.vm.globals_i32.get(352usize).copied(),
            "__c_352" => self.vm.globals_i32.get(353usize).copied(),
            "__c_353" => self.vm.globals_i32.get(354usize).copied(),
            "__c_354" => self.vm.globals_i32.get(355usize).copied(),
            "__c_355" => self.vm.globals_i32.get(356usize).copied(),
            "__c_356" => self.vm.globals_i32.get(357usize).copied(),
            "__c_357" => self.vm.globals_i32.get(358usize).copied(),
            "__c_358" => self.vm.globals_i32.get(359usize).copied(),
            "__c_359" => self.vm.globals_i32.get(360usize).copied(),
            "__c_360" => self.vm.globals_i32.get(361usize).copied(),
            "__c_361" => self.vm.globals_i32.get(362usize).copied(),
            "__c_362" => self.vm.globals_i32.get(363usize).copied(),
            "__c_363" => self.vm.globals_i32.get(364usize).copied(),
            "__c_364" => self.vm.globals_i32.get(365usize).copied(),
            "__c_365" => self.vm.globals_i32.get(366usize).copied(),
            "__c_366" => self.vm.globals_i32.get(367usize).copied(),
            "__c_367" => self.vm.globals_i32.get(368usize).copied(),
            "__c_368" => self.vm.globals_i32.get(369usize).copied(),
            "__c_369" => self.vm.globals_i32.get(370usize).copied(),
            "__c_370" => self.vm.globals_i32.get(371usize).copied(),
            "__c_371" => self.vm.globals_i32.get(372usize).copied(),
            "__c_372" => self.vm.globals_i32.get(373usize).copied(),
            "__c_373" => self.vm.globals_i32.get(374usize).copied(),
            "__c_374" => self.vm.globals_i32.get(375usize).copied(),
            "__c_375" => self.vm.globals_i32.get(376usize).copied(),
            "__c_376" => self.vm.globals_i32.get(377usize).copied(),
            "__c_377" => self.vm.globals_i32.get(378usize).copied(),
            "__c_378" => self.vm.globals_i32.get(379usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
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
        let res = DISPATCH.call_unentered_direct_p_unit_ret_i32(vm, 3usize, host);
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

