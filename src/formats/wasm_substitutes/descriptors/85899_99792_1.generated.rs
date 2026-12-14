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

//! Generated native Rust WebAssembly substitute descriptors `85899_99792_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 1usize, 2usize, 3usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize];
const FN_0_CALLEES: &[usize] = &[93usize];
const FN_1_CALLEES: &[usize] = &[0usize, 93usize];
const FN_2_CALLEES: &[usize] = &[0usize, 93usize];
const FN_3_CALLEES: &[usize] = &[0usize, 93usize];
const FN_4_CALLEES: &[usize] = &[0usize, 93usize];
const FN_5_GLOBALS: &[usize] = &[1usize];
const FN_5_CALLEES: &[usize] = &[0usize, 93usize];
const FN_6_GLOBALS: &[usize] = &[1usize];
const FN_6_CALLEES: &[usize] = &[0usize, 10usize, 93usize];
const FN_7_GLOBALS: &[usize] = &[1usize];
const FN_7_CALLEES: &[usize] = &[0usize, 11usize, 93usize];
const FN_8_GLOBALS: &[usize] = &[1usize];
const FN_8_CALLEES: &[usize] = &[0usize, 0usize, 93usize];
const FN_9_GLOBALS: &[usize] = &[1usize];
const FN_9_CALLEES: &[usize] = &[0usize, 12usize, 93usize];
const FN_10_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_10_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_11_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_11_CALLEES: &[usize] = &[0usize, 2usize, 93usize];
const FN_12_CALLEES: &[usize] = &[0usize, 112usize];
const FN_13_CALLEES: &[usize] = &[0usize, 112usize];
const FN_14_CALLEES: &[usize] = &[0usize];
const FN_15_CALLEES: &[usize] = &[0usize, 2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 93usize];
const FN_19_CALLEES: &[usize] = &[0usize, 93usize];
const FN_20_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 93usize];
const FN_21_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_22_CALLEES: &[usize] = &[0usize, 6usize, 5usize];
const FN_23_CALLEES: &[usize] = &[0usize, 5usize];
const FN_24_CALLEES: &[usize] = &[0usize, 1usize];
const FN_25_GLOBALS: &[usize] = &[8usize];
const FN_25_CALLEES: &[usize] = &[0usize, 112usize];
const FN_26_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_26_CALLEES: &[usize] = &[0usize, 6usize, 5usize, 93usize];
const FN_27_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_27_CALLEES: &[usize] = &[0usize, 5usize, 7usize, 93usize];
const FN_28_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_28_CALLEES: &[usize] = &[0usize, 11usize, 8usize, 93usize];
const FN_29_CALLEES: &[usize] = &[0usize, 93usize];
const FN_30_CALLEES: &[usize] = &[0usize, 93usize];
const FN_31_CALLEES: &[usize] = &[0usize, 93usize];
const FN_32_CALLEES: &[usize] = &[0usize, 93usize];
const FN_33_CALLEES: &[usize] = &[0usize, 1usize, 113usize, 0usize, 93usize];
const FN_34_CALLEES: &[usize] = &[0usize, 0usize, 113usize, 1usize, 93usize];
const FN_35_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_35_CALLEES: &[usize] = &[0usize, 93usize, 19usize];
const FN_36_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_36_CALLEES: &[usize] = &[0usize, 93usize, 20usize];
const FN_37_CALLEES: &[usize] = &[0usize, 19usize, 113usize, 20usize, 17usize];
const FN_38_CALLEES: &[usize] = &[0usize, 20usize, 113usize, 19usize, 17usize];
const FN_39_CALLEES: &[usize] = &[0usize, 114usize];
const FN_40_CALLEES: &[usize] = &[0usize, 114usize];
const FN_41_CALLEES: &[usize] = &[0usize, 114usize];
const FN_42_CALLEES: &[usize] = &[0usize, 0usize, 113usize];
const FN_43_CALLEES: &[usize] = &[0usize, 1usize, 93usize, 113usize];
const FN_44_GLOBALS: &[usize] = &[8usize, 2usize];
const FN_44_CALLEES: &[usize] = &[0usize, 112usize, 93usize, 2usize, 94usize, 0usize, 19usize, 17usize, 5usize, 7usize, 25usize, 115usize];
const FN_45_CALLEES: &[usize] = &[0usize, 26usize, 93usize];
const FN_46_CALLEES: &[usize] = &[0usize, 26usize, 93usize];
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
const FN_57_CALLEES: &[usize] = &[0usize, 93usize];
const FN_58_CALLEES: &[usize] = &[0usize, 93usize];
const FN_59_CALLEES: &[usize] = &[0usize, 0usize];
const FN_60_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_61_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_62_CALLEES: &[usize] = &[0usize, 93usize];
const FN_63_CALLEES: &[usize] = &[0usize, 14usize];
const FN_64_CALLEES: &[usize] = &[0usize];
const FN_65_GLOBALS: &[usize] = &[15usize];
const FN_65_CALLEES: &[usize] = &[0usize, 18usize, 2usize, 10usize];
const FN_66_CALLEES: &[usize] = &[0usize];
const FN_67_GLOBALS: &[usize] = &[15usize];
const FN_67_CALLEES: &[usize] = &[0usize, 20usize, 2usize, 10usize];
const FN_68_CALLEES: &[usize] = &[0usize, 13usize, 9usize, 113usize, 114usize, 1usize];
const FN_69_CALLEES: &[usize] = &[0usize, 11usize, 13usize, 116usize, 0usize, 113usize, 114usize, 13usize, 9usize, 20usize, 95usize, 117usize];
const FN_70_CALLEES: &[usize] = &[0usize, 1usize, 9usize, 0usize, 96usize];
const FN_71_CALLEES: &[usize] = &[0usize, 9usize, 11usize, 13usize, 0usize, 0usize, 96usize];
const FN_72_CALLEES: &[usize] = &[0usize, 2usize, 93usize, 24usize, 118usize, 1usize, 119usize, 120usize, 121usize, 0usize, 19usize, 17usize, 116usize, 114usize, 2usize, 12usize, 1usize];
const FN_73_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 24usize, 118usize, 93usize, 14usize, 122usize, 123usize, 120usize, 1usize, 0usize, 96usize];
const FN_74_CALLEES: &[usize] = &[0usize, 19usize, 14usize, 93usize];
const FN_75_CALLEES: &[usize] = &[0usize, 25usize, 14usize, 93usize];
const FN_76_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 24usize, 16usize, 19usize, 20usize, 96usize];
const FN_77_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 14usize, 14usize, 19usize, 96usize];
const FN_78_GLOBALS: &[usize] = &[8usize];
const FN_78_CALLEES: &[usize] = &[0usize, 112usize, 14usize, 15usize, 93usize, 13usize, 14usize, 14usize, 10usize, 114usize, 15usize, 20usize, 2usize, 25usize, 96usize];
const FN_79_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_80_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_81_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 14usize, 14usize, 2usize, 16usize, 24usize, 121usize, 114usize, 117usize, 2usize, 96usize];
const FN_82_CALLEES: &[usize] = &[0usize, 19usize];
const FN_83_CALLEES: &[usize] = &[0usize, 26usize, 19usize, 1usize];
const FN_84_CALLEES: &[usize] = &[0usize, 26usize, 28usize, 0usize];
const FN_85_CALLEES: &[usize] = &[0usize, 2usize, 93usize, 26usize, 19usize, 1usize];
const FN_86_CALLEES: &[usize] = &[0usize, 26usize, 19usize, 93usize, 9usize, 1usize, 96usize, 11usize, 13usize];
const FN_87_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 93usize, 26usize, 19usize, 13usize, 96usize, 14usize];
const FN_88_CALLEES: &[usize] = &[0usize, 1usize, 93usize, 26usize, 19usize, 20usize, 21usize, 9usize, 96usize, 113usize, 95usize, 13usize];
const FN_89_GLOBALS: &[usize] = &[8usize];
const FN_89_CALLEES: &[usize] = &[0usize, 0usize, 5usize, 93usize, 19usize, 0usize, 17usize];
const FN_90_CALLEES: &[usize] = &[0usize, 26usize, 19usize, 93usize, 1usize, 5usize, 29usize, 9usize, 96usize, 113usize, 95usize, 117usize, 121usize, 13usize];
const FN_91_CALLEES: &[usize] = &[0usize, 24usize, 118usize, 119usize, 120usize, 121usize];
const FN_92_CALLEES: &[usize] = &[0usize, 93usize, 0usize, 124usize, 125usize, 9usize, 24usize, 17usize, 0usize, 96usize];
const FN_93_CALLEES: &[usize] = &[0usize, 93usize];
const FN_94_CALLEES: &[usize] = &[0usize, 93usize];
const FN_95_CALLEES: &[usize] = &[0usize, 0usize];
const FN_96_CALLEES: &[usize] = &[0usize];
const FN_97_CALLEES: &[usize] = &[0usize, 93usize];
const FN_98_CALLEES: &[usize] = &[0usize, 3usize];
const FN_99_CALLEES: &[usize] = &[0usize, 93usize];
const FN_100_CALLEES: &[usize] = &[0usize, 93usize];
const FN_101_CALLEES: &[usize] = &[0usize, 93usize];
const FN_102_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_102_CALLEES: &[usize] = &[0usize, 31usize, 93usize];
const FN_103_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_103_CALLEES: &[usize] = &[0usize, 33usize, 93usize, 32usize];
const FN_104_GLOBALS: &[usize] = &[1usize];
const FN_104_CALLEES: &[usize] = &[0usize, 93usize];
const FN_105_GLOBALS: &[usize] = &[1usize];
const FN_105_CALLEES: &[usize] = &[0usize, 39usize, 93usize, 15usize];
const FN_106_GLOBALS: &[usize] = &[1usize];
const FN_106_CALLEES: &[usize] = &[0usize, 93usize];
const FN_107_GLOBALS: &[usize] = &[1usize];
const FN_107_CALLEES: &[usize] = &[0usize, 10usize, 93usize];
const FN_108_GLOBALS: &[usize] = &[1usize];
const FN_108_CALLEES: &[usize] = &[0usize, 11usize, 93usize];
const FN_109_CALLEES: &[usize] = &[0usize, 126usize];
const FN_110_CALLEES: &[usize] = &[0usize, 126usize];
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
const FN_120_CALLEES: &[usize] = &[0usize, 126usize, 93usize, 44usize];
const FN_121_CALLEES: &[usize] = &[0usize, 46usize];
const FN_122_CALLEES: &[usize] = &[0usize, 47usize];
const FN_123_GLOBALS: &[usize] = &[16usize];
const FN_123_CALLEES: &[usize] = &[0usize, 126usize, 45usize, 11usize, 8usize, 33usize, 0usize, 3usize];
const FN_124_GLOBALS: &[usize] = &[16usize, 19usize, 18usize];
const FN_124_CALLEES: &[usize] = &[0usize, 126usize];
const FN_125_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_125_CALLEES: &[usize] = &[0usize, 49usize, 46usize, 93usize];
const FN_126_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_126_CALLEES: &[usize] = &[0usize, 50usize, 47usize, 93usize];
const FN_127_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_127_CALLEES: &[usize] = &[0usize, 51usize, 48usize, 93usize];
const FN_128_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize, 1usize];
const FN_128_CALLEES: &[usize] = &[0usize, 126usize, 93usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_129_GLOBALS: &[usize] = &[16usize, 2usize, 19usize, 18usize];
const FN_129_CALLEES: &[usize] = &[0usize, 126usize, 93usize, 45usize, 26usize, 31usize, 33usize, 44usize];
const FN_130_CALLEES: &[usize] = &[0usize, 57usize, 33usize, 93usize, 46usize, 47usize];
const FN_131_CALLEES: &[usize] = &[0usize, 93usize];
const FN_132_CALLEES: &[usize] = &[0usize, 93usize];
const FN_133_CALLEES: &[usize] = &[0usize, 93usize];
const FN_134_CALLEES: &[usize] = &[0usize, 93usize];
const FN_135_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_135_CALLEES: &[usize] = &[0usize, 93usize, 32usize, 19usize, 31usize];
const FN_136_GLOBALS: &[usize] = &[16usize, 1usize];
const FN_136_CALLEES: &[usize] = &[0usize, 93usize, 0usize, 113usize, 1usize, 2usize];
const FN_137_CALLEES: &[usize] = &[0usize, 32usize, 9usize];
const FN_138_CALLEES: &[usize] = &[0usize, 32usize, 10usize];
const FN_139_CALLEES: &[usize] = &[0usize, 32usize, 11usize];
const FN_140_GLOBALS: &[usize] = &[19usize];
const FN_140_CALLEES: &[usize] = &[0usize, 126usize];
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
const FN_151_CALLEES: &[usize] = &[0usize, 2usize, 27usize, 1usize];
const FN_152_GLOBALS: &[usize] = &[21usize];
const FN_152_CALLEES: &[usize] = &[0usize, 53usize, 93usize];
const FN_153_CALLEES: &[usize] = &[0usize];
const FN_154_GLOBALS: &[usize] = &[21usize];
const FN_154_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 93usize];
const FN_155_GLOBALS: &[usize] = &[21usize];
const FN_155_CALLEES: &[usize] = &[0usize, 93usize];
const FN_156_CALLEES: &[usize] = &[0usize, 55usize];
const FN_157_CALLEES: &[usize] = &[0usize, 10usize, 0usize, 93usize, 73usize];
const FN_158_CALLEES: &[usize] = &[0usize, 45usize, 57usize, 33usize, 73usize];
const FN_159_CALLEES: &[usize] = &[0usize, 5usize, 73usize, 1usize];
const FN_160_CALLEES: &[usize] = &[0usize, 6usize];
const FN_161_GLOBALS: &[usize] = &[8usize];
const FN_161_CALLEES: &[usize] = &[0usize, 93usize, 27usize, 1usize, 0usize];
const FN_162_GLOBALS: &[usize] = &[8usize, 1usize];
const FN_162_CALLEES: &[usize] = &[0usize, 93usize, 60usize];
const FN_163_GLOBALS: &[usize] = &[16usize, 1usize, 19usize];
const FN_163_CALLEES: &[usize] = &[0usize, 60usize, 93usize, 0usize, 112usize, 37usize, 46usize];
const FN_164_GLOBALS: &[usize] = &[1usize];
const FN_164_CALLEES: &[usize] = &[0usize, 61usize, 93usize, 2usize];
const FN_165_GLOBALS: &[usize] = &[1usize];
const FN_165_CALLEES: &[usize] = &[0usize, 61usize, 93usize, 3usize];
const FN_166_GLOBALS: &[usize] = &[1usize];
const FN_166_CALLEES: &[usize] = &[0usize, 61usize, 93usize, 4usize];
const FN_167_GLOBALS: &[usize] = &[1usize];
const FN_167_CALLEES: &[usize] = &[0usize, 62usize, 93usize, 39usize];
const FN_168_GLOBALS: &[usize] = &[1usize];
const FN_168_CALLEES: &[usize] = &[0usize, 62usize, 93usize, 40usize];
const FN_169_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 25usize, 1usize, 10usize, 1usize, 0usize, 15usize, 96usize, 73usize];
const FN_170_CALLEES: &[usize] = &[0usize, 2usize, 27usize];
const FN_171_CALLEES: &[usize] = &[0usize, 75usize, 97usize];
const FN_172_CALLEES: &[usize] = &[0usize, 127usize];
const FN_173_CALLEES: &[usize] = &[0usize, 127usize];
const FN_174_CALLEES: &[usize] = &[0usize, 76usize];
const FN_175_CALLEES: &[usize] = &[0usize, 76usize];
const FN_176_CALLEES: &[usize] = &[0usize, 76usize];
const FN_177_CALLEES: &[usize] = &[0usize, 76usize];
const FN_178_GLOBALS: &[usize] = &[21usize];
const FN_178_CALLEES: &[usize] = &[0usize, 54usize, 93usize];
const FN_179_CALLEES: &[usize] = &[0usize, 93usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 27usize, 10usize, 15usize, 0usize, 96usize];
const FN_181_CALLEES: &[usize] = &[0usize, 14usize, 27usize, 1usize, 2usize, 10usize, 15usize, 96usize, 53usize];
const FN_182_CALLEES: &[usize] = &[0usize, 93usize, 1usize, 28usize, 27usize, 25usize, 0usize, 10usize, 1usize, 0usize, 96usize, 53usize];
const FN_183_GLOBALS: &[usize] = &[21usize];
const FN_183_CALLEES: &[usize] = &[0usize, 83usize, 73usize, 75usize, 84usize];
const FN_184_CALLEES: &[usize] = &[0usize, 68usize, 86usize];
const FN_185_CALLEES: &[usize] = &[0usize, 85usize, 73usize];
const FN_186_CALLEES: &[usize] = &[0usize, 25usize, 2usize, 27usize];
const FN_187_CALLEES: &[usize] = &[0usize, 75usize, 93usize, 27usize, 28usize, 2usize, 1usize, 10usize, 1usize, 96usize, 53usize, 1usize, 113usize, 0usize, 0usize, 129usize, 25usize, 130usize, 89usize];
const FN_188_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 54usize, 93usize, 90usize, 73usize];
const FN_189_GLOBALS: &[usize] = &[21usize, 2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 54usize, 93usize, 90usize, 73usize];
const FN_190_CALLEES: &[usize] = &[0usize, 92usize, 69usize, 86usize, 93usize];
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
const FN_201_CALLEES: &[usize] = &[0usize, 24usize, 89usize, 23usize];
const FN_202_CALLEES: &[usize] = &[0usize, 2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 2usize];
const FN_204_CALLEES: &[usize] = &[0usize, 0usize, 93usize];
const FN_205_CALLEES: &[usize] = &[0usize, 1usize, 93usize];
const FN_206_CALLEES: &[usize] = &[0usize, 93usize];
const FN_207_CALLEES: &[usize] = &[0usize, 93usize];
const FN_208_CALLEES: &[usize] = &[0usize, 93usize];
const FN_209_CALLEES: &[usize] = &[0usize, 0usize, 93usize, 1usize, 0usize];
const FN_210_CALLEES: &[usize] = &[0usize, 93usize, 1usize];
const FN_211_CALLEES: &[usize] = &[0usize, 14usize, 14usize];
const FN_212_CALLEES: &[usize] = &[0usize, 15usize, 14usize];
const FN_213_CALLEES: &[usize] = &[0usize, 1usize];
const FN_214_CALLEES: &[usize] = &[0usize, 25usize, 16usize];
const FN_215_CALLEES: &[usize] = &[0usize, 38usize, 16usize];
const FN_216_CALLEES: &[usize] = &[0usize, 26usize, 16usize];
const FN_217_CALLEES: &[usize] = &[0usize, 4usize, 6usize];
const FN_218_CALLEES: &[usize] = &[0usize, 2usize, 16usize];
const FN_219_CALLEES: &[usize] = &[0usize, 1usize, 16usize];
const FN_220_CALLEES: &[usize] = &[0usize, 93usize, 9usize, 11usize, 131usize, 13usize, 2usize, 29usize, 96usize];
const FN_221_CALLEES: &[usize] = &[0usize, 6usize, 1usize, 0usize, 93usize, 8usize, 124usize];
const FN_222_CALLEES: &[usize] = &[0usize, 9usize, 13usize, 26usize, 11usize, 0usize, 1usize, 96usize];
const FN_223_CALLEES: &[usize] = &[0usize, 1usize, 2usize, 14usize, 26usize, 39usize, 16usize, 1usize];
const FN_224_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 19usize, 1usize];
const FN_225_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 19usize, 1usize, 93usize];
const FN_226_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 19usize, 0usize, 93usize, 1usize, 2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 93usize];
const FN_228_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 19usize, 9usize, 0usize, 93usize, 2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 1usize, 5usize, 29usize, 93usize];
const FN_230_CALLEES: &[usize] = &[0usize, 0usize, 26usize, 21usize, 1usize, 1usize, 19usize, 13usize, 4usize, 14usize, 96usize, 93usize];
const FN_231_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 20usize, 19usize];
const FN_232_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 19usize, 1usize, 2usize, 14usize];
const FN_233_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 1usize, 20usize, 21usize, 72usize, 93usize, 19usize, 0usize, 1usize, 11usize, 2usize, 13usize, 14usize, 96usize, 10usize];
const FN_234_CALLEES: &[usize] = &[0usize, 93usize, 132usize];
const FN_235_CALLEES: &[usize] = &[0usize];
const FN_236_CALLEES: &[usize] = &[0usize];
const FN_237_CALLEES: &[usize] = &[0usize];
const FN_238_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 19usize, 1usize, 0usize, 93usize, 1usize, 0usize];
const FN_239_CALLEES: &[usize] = &[0usize, 0usize, 7usize, 8usize, 14usize, 9usize, 13usize, 1usize, 26usize, 19usize, 1usize, 93usize, 14usize, 0usize, 15usize, 110usize, 96usize, 2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 19usize, 1usize, 5usize, 6usize, 14usize, 11usize, 13usize, 2usize, 0usize, 10usize, 9usize, 8usize, 4usize, 5usize];
const FN_241_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 26usize, 19usize, 1usize, 2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 1usize, 93usize, 26usize, 19usize, 1usize, 12usize, 75usize, 0usize, 13usize, 10usize, 9usize, 14usize, 96usize];
const FN_243_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 26usize, 19usize, 1usize, 0usize, 96usize, 93usize];
const FN_244_CALLEES: &[usize] = &[0usize, 0usize, 17usize, 13usize, 1usize, 26usize, 19usize, 1usize, 0usize, 93usize, 96usize];
const FN_245_CALLEES: &[usize] = &[0usize, 133usize];
const FN_246_CALLEES: &[usize] = &[0usize, 104usize, 30usize, 133usize, 1usize, 93usize, 14usize];
const FN_247_CALLEES: &[usize] = &[0usize, 7usize, 0usize, 4usize];
const FN_248_CALLEES: &[usize] = &[0usize, 104usize, 30usize, 133usize, 1usize, 93usize, 14usize];
const FN_249_CALLEES: &[usize] = &[0usize, 30usize, 119usize, 1usize, 93usize, 8usize, 124usize, 14usize];
const FN_250_CALLEES: &[usize] = &[0usize, 119usize, 93usize];
const FN_251_CALLEES: &[usize] = &[0usize, 119usize, 26usize, 93usize];
const FN_252_CALLEES: &[usize] = &[0usize, 3usize, 6usize, 26usize, 0usize, 4usize, 2usize, 0usize];
const FN_253_CALLEES: &[usize] = &[0usize, 119usize, 2usize, 1usize, 0usize, 26usize, 1usize, 120usize, 122usize, 123usize, 134usize, 0usize];
const FN_254_CALLEES: &[usize] = &[0usize, 119usize, 3usize, 0usize, 1usize, 0usize, 2usize, 26usize, 0usize, 0usize, 1usize, 0usize];
const FN_255_CALLEES: &[usize] = &[0usize, 26usize, 133usize, 10usize, 93usize, 1usize, 132usize, 123usize, 135usize, 131usize];
const FN_256_CALLEES: &[usize] = &[0usize, 123usize, 73usize, 122usize, 13usize, 119usize, 14usize, 96usize, 93usize, 0usize];
const FN_257_CALLEES: &[usize] = &[0usize, 119usize, 73usize, 26usize, 120usize, 1usize];
const FN_258_CALLEES: &[usize] = &[0usize, 26usize, 4usize, 1usize];
const FN_259_CALLEES: &[usize] = &[0usize, 119usize, 122usize, 123usize, 134usize, 1usize, 1usize];
const FN_260_CALLEES: &[usize] = &[0usize];
const FN_261_CALLEES: &[usize] = &[0usize, 20usize, 93usize, 136usize, 0usize, 11usize, 16usize, 119usize, 26usize, 9usize, 96usize];
const FN_262_CALLEES: &[usize] = &[0usize, 1usize, 93usize, 0usize, 1usize];
const FN_263_CALLEES: &[usize] = &[0usize, 91usize, 111usize, 7usize, 13usize, 17usize, 0usize, 96usize, 2usize, 4usize, 93usize];
const FN_264_CALLEES: &[usize] = &[0usize, 122usize, 123usize];
const FN_265_CALLEES: &[usize] = &[0usize, 122usize, 123usize];
const FN_266_CALLEES: &[usize] = &[0usize, 119usize];
const FN_267_CALLEES: &[usize] = &[0usize, 137usize, 119usize, 26usize, 82usize, 122usize, 123usize];
const FN_268_CALLEES: &[usize] = &[0usize, 119usize, 137usize];
const FN_269_CALLEES: &[usize] = &[0usize, 119usize, 137usize];
const FN_270_CALLEES: &[usize] = &[0usize, 133usize, 2usize, 26usize, 132usize, 119usize];
const FN_271_CALLEES: &[usize] = &[0usize, 26usize, 106usize, 1usize];
const FN_272_CALLEES: &[usize] = &[0usize, 26usize, 133usize, 108usize, 10usize, 93usize, 1usize, 2usize, 132usize, 73usize, 114usize, 119usize];
const FN_273_CALLEES: &[usize] = &[0usize, 73usize];
const FN_274_CALLEES: &[usize] = &[0usize, 119usize, 73usize, 84usize, 103usize, 26usize, 1usize, 13usize, 14usize, 96usize, 93usize, 2usize, 122usize, 123usize, 1usize, 5usize, 107usize, 3usize, 1usize, 105usize, 0usize, 120usize, 132usize, 2usize];
const FN_275_CALLEES: &[usize] = &[0usize, 119usize];
const FN_276_CALLEES: &[usize] = &[0usize, 119usize];
const FN_277_CALLEES: &[usize] = &[0usize, 119usize, 0usize, 0usize, 16usize];
const FN_278_CALLEES: &[usize] = &[0usize, 85usize, 0usize, 0usize, 16usize];
const FN_279_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 6usize, 0usize];
const FN_280_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 85usize, 0usize];
const FN_281_CALLEES: &[usize] = &[0usize, 1usize, 6usize];
const FN_282_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_283_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_284_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 0usize];
const FN_285_CALLEES: &[usize] = &[0usize, 123usize, 119usize, 122usize];
const FN_286_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 0usize, 3usize, 2usize, 0usize, 29usize, 0usize, 3usize, 0usize, 16usize];
const FN_287_CALLEES: &[usize] = &[0usize, 3usize, 119usize, 105usize, 0usize, 123usize, 1usize, 85usize, 2usize, 0usize, 74usize, 6usize, 83usize, 12usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize, 1usize];
const FN_288_CALLEES: &[usize] = &[0usize, 3usize, 119usize, 0usize, 1usize, 123usize, 0usize, 74usize, 85usize, 2usize, 6usize, 12usize, 10usize, 1usize, 0usize, 3usize, 0usize];
const FN_289_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 3usize, 119usize, 74usize, 0usize, 6usize, 123usize, 0usize, 113usize, 1usize, 1usize, 2usize, 85usize, 2usize, 12usize, 86usize, 0usize, 1usize, 0usize, 3usize, 0usize, 3usize, 1usize];
const FN_290_CALLEES: &[usize] = &[0usize, 3usize, 119usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize, 3usize, 1usize, 26usize, 0usize];
const FN_291_CALLEES: &[usize] = &[0usize, 26usize, 132usize, 1usize];
const FN_292_CALLEES: &[usize] = &[0usize, 26usize, 132usize, 1usize];
const FN_293_CALLEES: &[usize] = &[0usize, 1usize, 137usize, 1usize, 1usize, 0usize, 6usize, 12usize, 0usize, 93usize, 139usize, 0usize];
const FN_294_CALLEES: &[usize] = &[0usize, 123usize, 5usize, 119usize, 2usize, 1usize, 1usize, 26usize, 1usize, 0usize, 6usize, 93usize, 139usize, 1usize, 0usize, 0usize, 0usize, 2usize, 3usize, 120usize, 1usize, 0usize, 3usize, 122usize, 3usize, 4usize, 4usize];
const FN_295_CALLEES: &[usize] = &[0usize, 1usize, 119usize, 1usize, 3usize, 5usize, 0usize, 6usize, 1usize, 13usize, 16usize, 93usize, 14usize, 73usize, 0usize, 96usize];
const FN_296_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 1usize, 3usize, 5usize, 6usize, 0usize, 2usize, 73usize, 93usize, 1usize, 0usize, 14usize, 96usize, 26usize, 2usize, 1usize, 8usize, 132usize, 7usize, 16usize];
const FN_297_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 26usize, 19usize, 18usize, 14usize, 19usize, 96usize];
const FN_298_CALLEES: &[usize] = &[0usize, 88usize, 80usize, 13usize, 26usize, 1usize, 2usize, 16usize, 1usize, 96usize];
const FN_299_CALLEES: &[usize] = &[0usize, 119usize, 26usize, 93usize, 73usize];
const FN_300_CALLEES: &[usize] = &[0usize, 26usize, 132usize, 1usize];
const FN_301_CALLEES: &[usize] = &[0usize, 119usize, 1usize, 12usize, 0usize, 0usize];
const FN_302_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 0usize, 0usize, 93usize, 1usize, 96usize, 0usize];
const FN_303_CALLEES: &[usize] = &[0usize, 119usize, 26usize, 93usize, 132usize, 73usize, 13usize, 14usize, 96usize];
const FN_304_CALLEES: &[usize] = &[0usize, 93usize, 2usize, 1usize, 24usize, 122usize, 123usize, 131usize, 120usize];
const FN_305_CALLEES: &[usize] = &[0usize, 119usize, 13usize, 14usize, 96usize, 93usize, 19usize, 0usize];
const FN_306_CALLEES: &[usize] = &[0usize, 0usize, 1usize, 26usize, 19usize, 1usize, 2usize];
const FN_307_CALLEES: &[usize] = &[0usize, 1usize, 14usize, 13usize, 1usize, 26usize, 19usize, 9usize, 93usize, 14usize, 15usize, 0usize, 8usize, 124usize, 0usize, 110usize, 96usize, 1usize, 0usize];
const FN_308_CALLEES: &[usize] = &[0usize, 1usize, 26usize, 19usize, 21usize, 10usize, 13usize, 1usize, 15usize, 14usize, 0usize, 93usize, 96usize, 0usize];
const FN_309_CALLEES: &[usize] = &[0usize, 15usize, 13usize, 1usize, 26usize, 19usize, 1usize, 9usize, 72usize, 93usize, 0usize, 14usize, 14usize, 0usize, 1usize, 96usize, 0usize];
const FN_310_CALLEES: &[usize] = &[0usize, 93usize, 1usize, 5usize, 0usize, 1usize, 0usize, 6usize, 4usize, 19usize, 26usize, 9usize, 76usize, 14usize, 13usize, 1usize, 1usize, 15usize, 14usize, 96usize, 11usize, 13usize, 2usize, 0usize, 10usize, 10usize, 2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 14usize, 9usize, 1usize, 93usize, 26usize, 19usize, 1usize, 15usize, 0usize, 1usize, 0usize, 8usize, 16usize, 22usize, 13usize, 14usize, 96usize, 2usize, 1usize];
const FN_312_CALLEES: &[usize] = &[0usize, 77usize, 15usize, 93usize, 1usize, 78usize, 79usize, 14usize, 0usize, 1usize, 0usize, 10usize, 13usize, 1usize, 26usize, 19usize, 1usize, 0usize, 9usize, 14usize, 96usize, 23usize];
const FN_313_CALLEES: &[usize] = &[0usize, 26usize, 19usize, 1usize, 93usize, 9usize, 4usize, 6usize, 5usize, 2usize, 1usize, 10usize, 0usize, 0usize, 14usize];
const FN_314_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 8usize, 9usize, 13usize, 1usize, 26usize, 19usize, 14usize, 93usize, 14usize, 96usize, 3usize, 2usize, 0usize, 0usize];
const FN_315_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 8usize, 14usize, 9usize, 93usize, 14usize, 13usize, 1usize, 26usize, 19usize, 0usize, 96usize, 72usize, 15usize, 16usize];
const FN_316_CALLEES: &[usize] = &[0usize, 17usize, 13usize, 26usize, 10usize, 132usize, 1usize, 18usize, 14usize, 93usize, 73usize, 96usize];
const FN_317_CALLEES: &[usize] = &[0usize, 26usize, 133usize, 10usize, 93usize, 14usize, 1usize, 132usize];
const FN_318_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 132usize, 10usize, 1usize, 1usize, 96usize, 14usize];
const FN_319_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 10usize, 93usize, 1usize, 14usize, 96usize, 132usize, 1usize, 119usize, 73usize, 0usize];
const FN_320_CALLEES: &[usize] = &[0usize, 26usize, 10usize, 93usize, 30usize, 132usize, 1usize, 1usize, 119usize, 6usize, 14usize, 13usize, 96usize, 138usize, 5usize, 8usize, 124usize, 90usize, 18usize];
const FN_321_CALLEES: &[usize] = &[0usize, 125usize, 26usize, 133usize, 31usize, 1usize, 132usize];
const FN_322_CALLEES: &[usize] = &[0usize, 26usize, 32usize, 133usize, 31usize, 1usize, 132usize, 10usize, 0usize];
const FN_323_CALLEES: &[usize] = &[0usize, 26usize, 32usize, 31usize, 30usize, 0usize, 2usize, 1usize, 13usize, 93usize, 14usize, 96usize];
const FN_324_CALLEES: &[usize] = &[0usize, 26usize, 133usize, 10usize, 93usize, 14usize, 1usize, 132usize];
const FN_325_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 10usize, 16usize, 132usize, 1usize, 1usize, 96usize, 93usize, 14usize];
const FN_326_CALLEES: &[usize] = &[0usize, 119usize, 26usize, 13usize, 1usize, 14usize, 96usize, 93usize, 139usize, 73usize, 3usize];
const FN_327_CALLEES: &[usize] = &[0usize, 3usize, 119usize, 73usize, 83usize, 103usize, 26usize];
const FN_328_CALLEES: &[usize] = &[0usize, 3usize, 119usize, 73usize, 81usize, 103usize, 26usize];
const FN_329_CALLEES: &[usize] = &[0usize, 26usize, 3usize, 119usize, 73usize, 1usize, 93usize, 139usize, 107usize];
const FN_330_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 0usize, 0usize, 16usize, 0usize, 3usize];
const FN_331_CALLEES: &[usize] = &[0usize, 74usize, 1usize, 2usize, 6usize, 12usize, 0usize, 1usize, 0usize, 3usize, 0usize, 119usize];
const FN_332_CALLEES: &[usize] = &[0usize, 113usize, 119usize, 1usize, 0usize, 1usize, 0usize, 0usize, 0usize, 85usize, 74usize, 2usize, 6usize, 0usize, 83usize, 1usize, 2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 119usize, 0usize, 85usize, 74usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 1usize, 83usize, 10usize, 11usize, 0usize, 3usize];
const FN_334_CALLEES: &[usize] = &[0usize, 119usize, 0usize, 26usize, 74usize, 1usize, 2usize, 6usize, 0usize, 12usize, 0usize, 3usize, 1usize, 0usize, 0usize];
const FN_335_CALLEES: &[usize] = &[0usize, 119usize, 0usize, 74usize, 1usize, 0usize, 6usize, 0usize, 2usize, 12usize, 0usize];
const FN_336_CALLEES: &[usize] = &[0usize, 119usize, 0usize, 26usize, 74usize, 1usize, 0usize, 6usize, 0usize, 0usize, 2usize, 12usize];
const FN_337_CALLEES: &[usize] = &[0usize, 13usize, 3usize, 14usize, 96usize, 1usize, 1usize, 6usize, 26usize, 0usize, 4usize, 132usize, 0usize, 0usize];
const FN_338_CALLEES: &[usize] = &[0usize, 119usize, 26usize, 1usize, 93usize, 139usize, 13usize, 14usize, 96usize, 1usize, 0usize];
const FN_339_CALLEES: &[usize] = &[0usize, 0usize, 120usize, 26usize, 132usize, 1usize, 16usize, 1usize, 96usize, 87usize, 1usize, 0usize, 7usize, 0usize, 13usize, 1usize, 3usize, 119usize, 74usize, 14usize, 0usize, 6usize, 12usize];
const FN_340_CALLEES: &[usize] = &[0usize, 0usize, 120usize, 26usize, 2usize, 3usize, 119usize, 0usize, 106usize, 1usize, 0usize, 0usize, 10usize, 1usize, 1usize];
const FN_341_CALLEES: &[usize] = &[0usize, 119usize, 26usize, 1usize, 1usize, 0usize, 3usize, 1usize, 3usize, 0usize, 0usize, 120usize, 0usize];
const FN_342_CALLEES: &[usize] = &[0usize, 26usize, 3usize, 119usize, 0usize, 109usize, 16usize, 3usize, 6usize, 1usize, 1usize, 96usize, 74usize, 1usize, 0usize, 6usize, 7usize, 0usize, 1usize, 2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 3usize, 119usize, 0usize, 74usize, 1usize, 0usize, 6usize, 12usize, 0usize, 3usize, 26usize, 1usize, 0usize, 120usize];
const FN_344_CALLEES: &[usize] = &[0usize, 119usize, 3usize, 0usize, 27usize, 16usize, 1usize, 0usize, 0usize, 26usize, 1usize, 0usize, 0usize, 0usize, 1usize, 7usize, 6usize, 93usize, 5usize, 2usize];
const FN_345_CALLEES: &[usize] = &[0usize, 71usize];
const FN_346_CALLEES: &[usize] = &[93usize];
const FN_364_CALLEES: &[usize] = &[93usize];
const FN_374_CALLEES: &[usize] = &[93usize];
const FN_375_CALLEES: &[usize] = &[93usize];
const FN_378_CALLEES: &[usize] = &[93usize];
const FN_379_CALLEES: &[usize] = &[93usize];
const FN_381_CALLEES: &[usize] = &[93usize];
const FN_383_CALLEES: &[usize] = &[93usize];
const FN_384_CALLEES: &[usize] = &[93usize];
const FN_386_CALLEES: &[usize] = &[93usize];
const FN_391_CALLEES: &[usize] = &[93usize];
const FN_394_CALLEES: &[usize] = &[128usize];
const FN_396_CALLEES: &[usize] = &[93usize];
const FN_408_CALLEES: &[usize] = &[93usize];
const FN_409_CALLEES: &[usize] = &[93usize];
const FN_410_CALLEES: &[usize] = &[93usize];
const FN_411_CALLEES: &[usize] = &[93usize];
const FN_412_CALLEES: &[usize] = &[119usize, 138usize];
const FN_413_CALLEES: &[usize] = &[137usize];
const FN_414_CALLEES: &[usize] = &[93usize];
const FN_415_CALLEES: &[usize] = &[93usize];
const FN_416_CALLEES: &[usize] = &[93usize];
const FN_417_CALLEES: &[usize] = &[93usize];
const FN_422_CALLEES: &[usize] = &[0usize, 93usize, 92usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_335_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_cb2cd107b2d7, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_342_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_99e64eee5d68, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eeb15bbcd44, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eeb15bbcd44_step), globals: &[], callees: FN_337_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_208_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5b572b22a427, step: None, globals: &[], callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d67e0424201a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d67e0424201a_step), globals: &[], callees: FN_338_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_344_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_254_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_252_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_322_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c37387f687ba, step: None, globals: &[], callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_331_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_329_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_324_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8591e361d0a4_step), globals: &[], callees: FN_284_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2c30a2bae54_step), globals: &[], callees: FN_283_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_7bfc2c7debb1_step), globals: &[], callees: FN_282_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f431ae52eb8_step), globals: &[], callees: FN_247_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a7189cf072, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_895d6a23e2c0, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_37bffad2129b, step: None, globals: &[], callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_26242b9c60f6, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_26242b9c60f6_step), globals: &[], callees: FN_327_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_317_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_325_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3c5be423beb1, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_3c5be423beb1_step), globals: &[], callees: FN_326_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_296_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_dcf85edc6eef, step: None, globals: &[], callees: FN_301_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_da2266d64bd1, step: None, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_bc264705c688_step), globals: &[], callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_84f13683107c, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c0b1d2e9eb84, step: None, globals: &[], callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_4ebea1e04c9c, step: None, globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_de541e425a12, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_303_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_319_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_280_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_312_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e707f6501dd7, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_318_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0052fdc27f5f, step: None, globals: &[], callees: FN_384_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_f8485933d3c0, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_9850ae67f6e4, step: None, globals: &[], callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf32016bed63, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0182fb599bfc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e5e5b26994a7, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_32a0d4d3ef30, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_00ef2e4a5ef6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_773aee108fae, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2695be77262d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_fa4006f5049a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_832b4bcc69ce, step: None, globals: &[], callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_a07e8e24d23d, step: None, globals: &[], callees: FN_412_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_f7de55c68b31, step: None, globals: &[], callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_c3189c8588a5, step: None, globals: &[], callees: FN_414_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_3703e1ea6014, step: None, globals: &[], callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_0853b9f4a1b3, step: None, globals: &[], callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6ab7da588dbe, step: None, globals: &[], callees: FN_300_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_069bfa53719d, step: None, globals: &[], callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_e543f68ef40c_step), globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_9cfc53e27b92, step: None, globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_b0762cdcd3df, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_dc76c533e5c1_step), globals: &[], callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_c2f490ba8f53_step), globals: &[], callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_eacfda1d67ff, step: None, globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_031e795b1926, step: None, globals: &[], callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c44a21b31e3f, step: None, globals: &[], callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_59d298e90968_step), globals: &[], callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d4a8af2f4ddb, step: None, globals: &[], callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_997d79bb39e3, step: None, globals: &[], callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_db32e1b4122d, step: None, globals: &[], callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_354ac915f767, step: None, globals: &[], callees: FN_417_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_315_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0fdec65bc44b, step: None, globals: &[], callees: FN_314_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_7212beda5000, step: None, globals: &[], callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_311_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_302_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6a416ba3c780, step: None, globals: &[], callees: FN_224_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_32f4754fd584, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_861ce46a13da, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192_1::ChunkFns::f_d0053e2f9d71, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I64_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_313_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_833791b44da0, step: None, globals: &[], callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6714069c5ab0, step: None, globals: &[], callees: FN_416_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_4a9f3ea0864c, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d7819f50fac_step), globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_99cbcc266eb4, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_70b2f4471899, step: None, globals: &[], callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_02ff2e8d5e93, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2df2b16965ed, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_051d0f6d698c, step: None, globals: &[], callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_ac88be950d0d, step: None, globals: &[], callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_78390cdd8efa, step: None, globals: &[], callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_46479eb1751a, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_f9883dba1401, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_3877a3860904, step: None, globals: &[], callees: FN_408_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ccdb77462f68, step: None, globals: &[], callees: FN_92_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a2bbffb5eaf8, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_39af1a6240b9, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_bbc02387632d, step: None, globals: &[], callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_8501d18d06be_step), globals: &[], callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_a30547cd5538, step: None, globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_23b88098f7d7, step: None, globals: &[], callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fa3927e9843b, step: None, globals: &[], callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_7c83684e8043, step: None, globals: &[], callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_53d4c1e4f00f, step: None, globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_3ca377a075ca, step: None, globals: &[], callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_679b6253dd4e, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_60037c6cca48, step: None, globals: &[], callees: FN_262_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_d80d3306241f, step: None, globals: &[], callees: FN_415_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_ccb73782b634_step), globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_865afc4e958b, step: None, globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_6051a944d6b9, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_80f8f668296d, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_2974fad1c86a, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_cf263e23421b, step: None, globals: &[], callees: FN_378_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_deb8160317ab, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1e310453301a, step: None, globals: &[], callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_014fc6c0e474, step: None, globals: &[], callees: FN_411_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_7abf57f14425, step: None, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_d065510bc248_step), globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a2b8a12efcb9, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_67ca762420fc_step), globals: &[], callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_0a868f6f5adb, step: None, globals: &[], callees: FN_422_CALLEES },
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
    (2229905u128, [0xbd, 0x1f, 0x5a, 0xb4, 0x45, 0x81, 0xcf, 0xff, 0xb5, 0x57, 0x77, 0x92, 0xd0, 0x73, 0xbe, 0x1c, 0x73, 0xc4, 0x12, 0xf2, 0x6e, 0xdf, 0x1e, 0xf6, 0x96, 0xee, 0x5b, 0xed, 0x40, 0x59, 0xe1, 0xcd]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/f1681@l8590013752",
    accounting_version: 2u32,
    wasm_sha256: [0x91, 0x4b, 0xd8, 0x26, 0x12, 0xe3, 0x31, 0xb7, 0x15, 0x20, 0x61, 0x6f, 0xf7, 0xd9, 0x91, 0x09, 0x54, 0xb3, 0x20, 0x87, 0xf4, 0xb0, 0xbf, 0xa8, 0x07, 0xdb, 0x52, 0x76, 0x6f, 0xd2, 0x58, 0x96],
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_96cdc31491a4, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_354_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_cb2cd107b2d7, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_c511a81c728b_step), globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_92a5ea52efc9, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eeb15bbcd44, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eeb15bbcd44_step), globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_5b572b22a427, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d67e0424201a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d67e0424201a_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_363_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c37387f687ba, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_348_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_343_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_37bffad2129b, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_07db18e06fe5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_07db18e06fe5_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3c5be423beb1, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_3c5be423beb1_step), globals: &[], callees: FN_345_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_315_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_331_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_337_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0fdec65bc44b, step: None, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2da8bf2f6b67, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_321_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_4a9f3ea0864c, step: None, globals: &[], callees: FN_326_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_325_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ccdb77462f68, step: None, globals: &[], callees: FN_92_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4526cf51de46, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_282_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_364_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_422_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_209_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8c0c35d66a80, step: None, globals: &[], callees: FN_365_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c31ffb472a1, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3456973d7724, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3456973d7724_step), globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3b3c485b1ee6, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3b3c485b1ee6_step), globals: &[], callees: FN_367_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_079a572b2a5b, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6253177d4e90, step: None, globals: &[], callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7_step), globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_92a5ea52efc9, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eeb15bbcd44, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eeb15bbcd44_step), globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f6f227f7fe6e, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d67e0424201a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d67e0424201a_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b74de1f455fd, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_b74de1f455fd_step), globals: &[], callees: FN_368_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c37387f687ba, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_348_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_343_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_37bffad2129b, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_07db18e06fe5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_07db18e06fe5_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3c5be423beb1, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_3c5be423beb1_step), globals: &[], callees: FN_345_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_315_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_331_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_337_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0fdec65bc44b, step: None, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2da8bf2f6b67, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_321_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_4a9f3ea0864c, step: None, globals: &[], callees: FN_326_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_325_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4526cf51de46, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_282_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_209_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8c0c35d66a80, step: None, globals: &[], callees: FN_365_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c31ffb472a1, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3456973d7724, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3456973d7724_step), globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3b3c485b1ee6, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3b3c485b1ee6_step), globals: &[], callees: FN_367_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_079a572b2a5b, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_15ca97116a9a, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_15ca97116a9a_step), globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6253177d4e90, step: None, globals: &[], callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7_step), globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_92a5ea52efc9, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eeb15bbcd44, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eeb15bbcd44_step), globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f6f227f7fe6e, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d67e0424201a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d67e0424201a_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b74de1f455fd, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_b74de1f455fd_step), globals: &[], callees: FN_368_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c37387f687ba, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_348_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_343_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_37bffad2129b, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_07db18e06fe5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_07db18e06fe5_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3c5be423beb1, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_3c5be423beb1_step), globals: &[], callees: FN_345_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_315_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_331_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_77_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_ed118a1656df, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_337_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0fdec65bc44b, step: None, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2da8bf2f6b67, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_321_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_b14e405c1700, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_4a9f3ea0864c, step: None, globals: &[], callees: FN_326_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_325_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_74_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4526cf51de46, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_282_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_209_CALLEES },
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

pub mod desc_4 {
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0eb50d540580_step), globals: &[], callees: FN_353_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_cb59052faaf3_step), globals: &[], callees: FN_355_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_8c0c35d66a80, step: None, globals: &[], callees: FN_365_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_4c31ffb472a1, step: None, globals: &[], callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_c9fe23e42eec_step), globals: &[], callees: FN_351_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_8fa8af57a94b_step), globals: &[], callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_ad6cd3866859_step), globals: &[], callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3456973d7724, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3456973d7724_step), globals: &[], callees: FN_366_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_3b3c485b1ee6, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_3b3c485b1ee6_step), globals: &[], callees: FN_367_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_079a572b2a5b, step: None, globals: &[], callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_fc1431ceb2a4_step), globals: &[], callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_04f79d5d9adf, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_04f79d5d9adf_step), globals: &[], callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5a7310198a7c_step), globals: &[], callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_d1204c9c0f96_step), globals: &[], callees: FN_361_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_6253177d4e90, step: None, globals: &[], callees: FN_364_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_61167c2c48b7_step), globals: &[], callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_92a5ea52efc9, step: None, globals: &[], callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_c183a3e02598, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_c183a3e02598_step), globals: &[], callees: FN_356_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_e3c76975f3b3, step: None, globals: &[], callees: FN_227_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_f6f227f7fe6e, step: None, globals: &[], callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_34bf5e602359, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_34bf5e602359_step), globals: &[], callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_0d99f03b9005_step), globals: &[], callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_696bf4303355_step), globals: &[], callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b388b69660e3, step: None, globals: &[], callees: FN_362_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aec1f47a436a_step), globals: &[], callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b74de1f455fd, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_b74de1f455fd_step), globals: &[], callees: FN_368_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_aa8df30830fe, step: None, globals: &[], callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_ec29e509ed1f, step: None, globals: &[], callees: FN_273_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_81a1fc06e07d_step), globals: &[], callees: FN_271_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_a419e6c70a8b, step: None, globals: &[], callees: FN_341_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_1b2a624cff13, step: None, globals: &[], callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_bc5774ced5e5_step), globals: &[], callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_5ff89b87c6b8_step), globals: &[], callees: FN_350_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_12b249b9a4bc, step: None, globals: &[], callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_aede3514fce0_step), globals: &[], callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_27a45f684f1f_step), globals: &[], callees: FN_348_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_d65cb2730dbe, step: None, globals: &[], callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c2cc5971b26b, step: None, globals: &[], callees: FN_343_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_2d15de3de222, step: None, globals: &[], callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_45d64a467d42, step: None, globals: &[], callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_07db18e06fe5, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_07db18e06fe5_step), globals: &[], callees: FN_346_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_442f595c3b57, step: None, globals: &[], callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_03d84b925e37, step: None, globals: &[], callees: FN_336_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0333c7af5136, step: None, globals: &[], callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_acbcc6448c86_step), globals: &[], callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_cbbff01c35f8, step: None, globals: &[], callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_dc58010da155_step), globals: &[], callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_dc65d780e631, step: None, globals: &[], callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_01c5f659c8ec, step: Some(ctb_wasm_sub_85899_99792_2::ChunkFns::f_01c5f659c8ec_step), globals: &[], callees: FN_345_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_07b48fdaec56, step: None, globals: &[], callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_6288797c786e_step), globals: &[], callees: FN_315_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_b5ec7337746b, step: None, globals: &[], callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_441ac2b13f1f_step), globals: &[], callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2528665ac503, step: None, globals: &[], callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_6f156aae567d_step), globals: &[], callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e, step: Some(ctb_wasm_sub_85899_88792_2::ChunkFns::f_e0e17e83b15e_step), globals: &[], callees: FN_299_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_fe3b3e2bb662_step), globals: &[], callees: FN_331_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_d1b11ed3f241, step: None, globals: &[], callees: FN_77_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8950e55cf334, step: None, globals: &[], callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_04b5dc12a38b, step: None, globals: &[], callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2ffc4f64548a, step: None, globals: &[], callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832, step: Some(ctb_wasm_sub_85899_88792::ChunkFns::f_e78373dac832_step), globals: &[], callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ccb2b153e0b3, step: None, globals: &[], callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_be58059b2040, step: None, globals: &[], callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_846a1e62d517, step: None, globals: &[], callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_09762e05b0c5, step: None, globals: &[], callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_12983fbfe9a4, step: None, globals: &[], callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_abd076428b0a, step: None, globals: &[], callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_959dfa7310a0_step), globals: &[], callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_615532da18e9, step: None, globals: &[], callees: FN_337_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_fce4dca608bd, step: None, globals: &[], callees: FN_334_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_bdc3932949a0, step: None, globals: &[], callees: FN_333_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2da8bf2f6b67, step: None, globals: &[], callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6a7d97ca54bc, step: None, globals: &[], callees: FN_330_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_45752a0688c6, step: None, globals: &[], callees: FN_321_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f34ede65f809, step: None, globals: &[], callees: FN_332_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_23dba6d7dd06, step: None, globals: &[], callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f681612d625d, step: None, globals: &[], callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_1db5af19703a, step: None, globals: &[], callees: FN_219_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_686b6e76d75b, step: None, globals: &[], callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_2e082b220194, step: None, globals: &[], callees: FN_208_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_591757d01125, step: None, globals: &[], callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5403bf57dcc5, step: None, globals: &[], callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_d32e82123751, step: None, globals: &[], callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_8fb4d43ce770, step: None, globals: &[], callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_5606f59d90e1, step: None, globals: &[], callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_83524e516c8f, step: None, globals: &[], callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_39282a7f20e8, step: None, globals: &[], callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_050c71bf3dac, step: None, globals: &[], callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_d57309c91c42_step), globals: &[], callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_a146ad2e89e7, step: None, globals: &[], callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0c9da71476d6, step: None, globals: &[], callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_38bcfc3482b4, step: None, globals: &[], callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0958758b045c, step: None, globals: &[], callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_0d4d98c86388, step: None, globals: &[], callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_80590c7cc065, step: None, globals: &[], callees: FN_326_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b, step: Some(ctb_wasm_sub_85899_99792::ChunkFns::f_40495c54ce5b_step), globals: &[], callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e0e0478da93c, step: None, globals: &[], callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_0208243df46a, step: None, globals: &[], callees: FN_325_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_2::ChunkFns::f_fb3aea01b1b3, step: None, globals: &[], callees: FN_74_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_893b80a6c42d, step: None, globals: &[], callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4526cf51de46, step: None, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_6b05a37ac1fc, step: None, globals: &[], callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_f70fe3715667, step: None, globals: &[], callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_3e5bff68d031, step: None, globals: &[], callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c7e2ea3afe7, step: Some(ctb_wasm_sub_85899_99792_1::ChunkFns::f_4c7e2ea3afe7_step), globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_c675129cb49a, step: None, globals: &[], callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f, step: Some(ctb_wasm_sub_85899_88792_1::ChunkFns::f_80218036d01f_step), globals: &[], callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_a82d411b4c2d, step: None, globals: &[], callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_76503d988970, step: None, globals: &[], callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_e2695469eab4, step: None, globals: &[], callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_6f4087bcf2a4, step: None, globals: &[], callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_bba75311b2b1, step: None, globals: &[], callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_860b3ebc007e, step: None, globals: &[], callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_752942e57b0b, step: None, globals: &[], callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_1::ChunkFns::f_73a9d0626920, step: None, globals: &[], callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792::ChunkFns::f_a1e666ddf4b1, step: None, globals: &[], callees: FN_282_CALLEES },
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
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_9adf95422141, step: None, globals: &[], callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232, step: Some(ctb_wasm_sub_85899_88792_3::ChunkFns::f_7c45f592b232_step), globals: &[], callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_91934c38f7ce, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_e0a86a5563dc, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_94269d7f0576, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_64a8037db1f6, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_3::ChunkFns::f_1020820aad8b, step: None, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_aabcda189c19, step: None, globals: &[], callees: FN_427_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792_3::ChunkFns::f_215a40b5a2d5, step: None, globals: &[], callees: FN_56_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_1b64c0e3645d, step: None, globals: &[], callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8e3732c17bba, step: None, globals: &[], callees: FN_209_CALLEES },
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

